use zbus::Connection;

use crate::dbus::{ManagerProxy, Unit};

pub async fn init() -> Result<ManagerProxy<'static>, String> {
    println!("Connecting to D-Bus");

    let conn = match Connection::system().await {
        Ok(c) => c,
        Err(e) => {
            return Err(format!("Failed to connect to D-Bus: {:?}", e));
        }
    };

    let proxy = match ManagerProxy::new(&conn).await {
        Ok(p) => p,
        Err(e) => {
            return Err(format!("Failed to create proxy: {:?}", e));
        }
    };

    println!("D-Bus connected");
    Ok(proxy)
}

pub async fn reload_units(proxy: &ManagerProxy<'static>) -> Result<Vec<Unit>, String> {
    println!("Reloading units");

    let list = match proxy.list_units().await {
        Ok(l) => l,
        Err(e) => {
            return Err(format!("Failed to list units: {:?}", e));
        }
    };

    let mut units = list
        .into_iter()
        .map(|u| Unit {
            name: u.0,
            description: u.1,
            load_state: u.2,
            active_state: u.3,
            sub_state: u.4,
            followed_unit: u.5,
            unit_object_path: u.6.to_string(),
            job_id: u.7,
            job_type: u.8,
            job_object_path: u.9.to_string(),
        })
        .collect::<Vec<_>>();
    units.sort_by_key(|u| u.name.clone());

    println!("Loaded {} units", units.len());

    Ok(units)
}
