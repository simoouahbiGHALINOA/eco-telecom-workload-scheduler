use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaintenanceWindow {
    pub id: String,
    pub start_minute: u32,
    pub end_minute: u32,
    pub network_elements: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobKind {
    Maintenance,
    NetworkChange,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkJob {
    pub id: String,
    pub kind: JobKind,
    pub priority: u32,
    pub requested_start: u32,
    pub duration_minutes: u32,
    pub window_id: String,
    pub network_elements: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledJob {
    pub id: String,
    pub kind: JobKind,
    pub window_id: String,
    pub start_minute: u32,
    pub end_minute: u32,
    pub priority: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeferredJob {
    pub id: String,
    pub reason: DeferredReason,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeferredReason {
    NoWindowTime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub scheduled: Vec<ScheduledJob>,
    pub deferred: Vec<DeferredJob>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleError {
    EmptyId,
    DuplicateId,
    InvalidWindow,
    InvalidDuration,
    UnknownWindow,
    EmptyNetworkElements,
    ElementOutsideWindow,
    DuplicateNetworkElement,
    TimeOverflow,
}

pub fn plan(windows: &[MaintenanceWindow], jobs: &[NetworkJob]) -> Result<Plan, ScheduleError> {
    let mut window_map = BTreeMap::new();
    for window in windows {
        validate_id(&window.id)?;
        if window.start_minute >= window.end_minute {
            return Err(ScheduleError::InvalidWindow);
        }
        if window.network_elements.is_empty() {
            return Err(ScheduleError::EmptyNetworkElements);
        }
        let mut elements = BTreeSet::new();
        for element in &window.network_elements {
            validate_id(element)?;
            if !elements.insert(element.as_str()) {
                return Err(ScheduleError::DuplicateNetworkElement);
            }
        }
        if window_map.insert(window.id.as_str(), window).is_some() {
            return Err(ScheduleError::DuplicateId);
        }
    }

    let mut job_ids = BTreeSet::new();
    for job in jobs {
        validate_id(&job.id)?;
        if !job_ids.insert(job.id.as_str()) {
            return Err(ScheduleError::DuplicateId);
        }
        if job.duration_minutes == 0 {
            return Err(ScheduleError::InvalidDuration);
        }
        if job.network_elements.is_empty() {
            return Err(ScheduleError::EmptyNetworkElements);
        }
        let window = window_map
            .get(job.window_id.as_str())
            .ok_or(ScheduleError::UnknownWindow)?;
        let mut elements = BTreeSet::new();
        for element in &job.network_elements {
            validate_id(element)?;
            if !elements.insert(element.as_str()) {
                return Err(ScheduleError::DuplicateNetworkElement);
            }
            if !window
                .network_elements
                .iter()
                .any(|allowed| allowed == element)
            {
                return Err(ScheduleError::ElementOutsideWindow);
            }
        }
        job.requested_start
            .checked_add(job.duration_minutes)
            .ok_or(ScheduleError::TimeOverflow)?;
    }

    let mut ordered = jobs.iter().collect::<Vec<_>>();
    ordered.sort_by(|left, right| {
        right
            .priority
            .cmp(&left.priority)
            .then_with(|| left.id.cmp(&right.id))
    });

    let mut scheduled = Vec::<ScheduledJob>::new();
    let mut deferred = Vec::new();
    for job in ordered {
        let window = window_map[job.window_id.as_str()];
        let mut candidate = job.requested_start.max(window.start_minute);
        let mut placed = None;
        while let Some(end_minute) = candidate.checked_add(job.duration_minutes) {
            if end_minute > window.end_minute {
                break;
            }
            let conflicting = scheduled
                .iter()
                .filter(|existing| {
                    existing.start_minute < end_minute
                        && candidate < existing.end_minute
                        && shares_element(job, existing, jobs)
                })
                .collect::<Vec<_>>();
            if conflicting.is_empty() {
                placed = Some((candidate, end_minute));
                break;
            }
            let next_candidate = conflicting
                .iter()
                .map(|existing| existing.end_minute)
                .min()
                .expect("conflicting jobs are present");
            if next_candidate <= candidate {
                break;
            }
            candidate = next_candidate;
        }

        if let Some((start_minute, end_minute)) = placed {
            scheduled.push(ScheduledJob {
                id: job.id.clone(),
                kind: job.kind,
                window_id: job.window_id.clone(),
                start_minute,
                end_minute,
                priority: job.priority,
            });
        } else {
            deferred.push(DeferredJob {
                id: job.id.clone(),
                reason: DeferredReason::NoWindowTime,
            });
        }
    }

    scheduled.sort_by(|left, right| {
        left.start_minute
            .cmp(&right.start_minute)
            .then_with(|| left.id.cmp(&right.id))
    });
    deferred.sort_by(|left, right| left.id.cmp(&right.id));
    Ok(Plan {
        scheduled,
        deferred,
    })
}

fn validate_id(id: &str) -> Result<(), ScheduleError> {
    if id.trim().is_empty() {
        Err(ScheduleError::EmptyId)
    } else {
        Ok(())
    }
}

fn shares_element(left: &NetworkJob, right: &ScheduledJob, jobs: &[NetworkJob]) -> bool {
    let Some(right_job) = jobs.iter().find(|job| job.id == right.id) else {
        return false;
    };
    left.network_elements
        .iter()
        .any(|element| right_job.network_elements.contains(element))
}

#[cfg(test)]
mod tests {
    use super::{DeferredReason, JobKind, MaintenanceWindow, NetworkJob, ScheduleError, plan};

    fn window() -> Vec<MaintenanceWindow> {
        vec![MaintenanceWindow {
            id: "night".into(),
            start_minute: 100,
            end_minute: 200,
            network_elements: vec!["router-a".into(), "router-b".into()],
        }]
    }

    fn job(id: &str, element: &str, priority: u32, duration: u32) -> NetworkJob {
        NetworkJob {
            id: id.into(),
            kind: JobKind::Maintenance,
            priority,
            requested_start: 100,
            duration_minutes: duration,
            window_id: "night".into(),
            network_elements: vec![element.into()],
        }
    }

    #[test]
    fn priority_wins_conflicts_and_jobs_use_the_earliest_available_slot() {
        let result = plan(
            &window(),
            &[
                job("routine", "router-a", 1, 30),
                job("urgent", "router-a", 9, 20),
            ],
        )
        .expect("valid plan");
        let urgent = result
            .scheduled
            .iter()
            .find(|item| item.id == "urgent")
            .expect("urgent scheduled");
        let routine = result
            .scheduled
            .iter()
            .find(|item| item.id == "routine")
            .expect("routine scheduled");
        assert_eq!(urgent.start_minute, 100);
        assert_eq!(routine.start_minute, 120);
    }

    #[test]
    fn independent_network_elements_can_run_concurrently() {
        let result = plan(
            &window(),
            &[job("a", "router-a", 2, 60), job("b", "router-b", 1, 60)],
        )
        .expect("valid plan");
        assert_eq!(result.scheduled.len(), 2);
        assert_eq!(
            result.scheduled[0].start_minute,
            result.scheduled[1].start_minute
        );
    }

    #[test]
    fn jobs_that_do_not_fit_the_window_are_deferred() {
        let mut too_late = job("late", "router-a", 1, 30);
        too_late.requested_start = 190;
        let result = plan(&window(), &[too_late]).expect("valid job");
        assert!(result.scheduled.is_empty());
        assert_eq!(result.deferred[0].reason, DeferredReason::NoWindowTime);
    }

    #[test]
    fn rejects_jobs_touching_elements_outside_the_window() {
        let invalid = job("invalid", "unknown", 1, 10);
        assert_eq!(
            plan(&window(), &[invalid]),
            Err(ScheduleError::ElementOutsideWindow)
        );
    }

    #[test]
    fn detects_overflow_before_planning() {
        let mut invalid = job("overflow", "router-a", 1, 2);
        invalid.requested_start = u32::MAX;
        assert_eq!(
            plan(&window(), &[invalid]),
            Err(ScheduleError::TimeOverflow)
        );
    }
}
