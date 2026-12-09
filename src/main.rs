use eco_telecom_workload_scheduler::{JobKind, MaintenanceWindow, NetworkJob, plan};

fn main() {
    let windows = [MaintenanceWindow {
        id: "overnight-core".into(),
        start_minute: 120,
        end_minute: 300,
        network_elements: vec!["core-router-1".into()],
    }];
    let jobs = [
        NetworkJob {
            id: "firmware-upgrade".into(),
            kind: JobKind::Maintenance,
            priority: 10,
            requested_start: 150,
            duration_minutes: 45,
            window_id: "overnight-core".into(),
            network_elements: vec!["core-router-1".into()],
        },
        NetworkJob {
            id: "routing-policy".into(),
            kind: JobKind::NetworkChange,
            priority: 4,
            requested_start: 150,
            duration_minutes: 30,
            window_id: "overnight-core".into(),
            network_elements: vec!["core-router-1".into()],
        },
    ];
    match plan(&windows, &jobs) {
        Ok(plan) => {
            for item in plan.scheduled {
                println!(
                    "{}: {:?} at {}–{}",
                    item.id, item.kind, item.start_minute, item.end_minute
                );
            }
            for item in plan.deferred {
                println!("{} deferred: {:?}", item.id, item.reason);
            }
        }
        Err(error) => {
            eprintln!("planning failed: {error:?}");
            std::process::exit(1);
        }
    }
}
