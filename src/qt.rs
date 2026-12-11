use std::{cell::RefCell, rc::Rc};

use futures_util::StreamExt;
use qtbridge::{QApp, QTableModel, QmlObject, include_bytes_qml, qobject};

use crate::{
    common,
    dbus::{ManagerProxy, Unit},
};

#[qobject]
impl Unit {
    qproperty!("name", Member = name, Constant);
    qproperty!("description", Member = description, Constant);
    qproperty!("load_state", Member = load_state, Constant);
    qproperty!("active_state", Member = active_state, Constant);
    qproperty!("sub_state", Member = sub_state, Constant);
    qproperty!("followed_unit", Member = followed_unit, Constant);
    qproperty!("unit_object_path", Member = unit_object_path, Constant);
    qproperty!("job_id", Member = job_id, Constant);
    qproperty!("job_type", Member = job_type, Constant);
    qproperty!("job_object_path", Member = job_object_path, Constant);
}

#[derive(Default, PartialEq)]
pub struct UnitTableModel(pub Vec<Unit>);

#[qobject(Base = QTableModel)]
impl QTableModel for UnitTableModel {
    type Item = String;

    fn row_count(&self) -> usize {
        self.0.len()
    }

    fn column_count(&self) -> usize {
        if self.0.is_empty() {
            0
        } else {
            3 // name, description, active_state
        }
    }

    fn get(&self, index: (usize, usize)) -> Option<&Self::Item> {
        let (row, col) = index;
        let item = self.0.get(row)?;

        match col {
            0 => Some(&item.name),
            1 => Some(&item.description),
            2 => Some(&item.active_state),

            _ => None,
        }
    }
}

#[derive(Default)]
struct Backend {
    manager_proxy: Option<ManagerProxy<'static>>,
    units: Rc<RefCell<UnitTableModel>>,
}

#[qobject(Singleton)]
impl Backend {
    qproperty!("units", Member = units, Notify = units_changed);

    #[qsignal]
    fn units_changed(&mut self);

    #[qslot]
    fn init(&self) {
        let handle = self.get_thread_handle();
        tokio::spawn(async move {
            let proxy = match common::init().await {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("{}", e);
                    return;
                }
            };
            handle.invoke_mut(move |backend| {
                backend.manager_proxy = Some(proxy);
                backend.reload_units();
                backend.start_job_listener();
            });
        });
    }

    #[qslot]
    fn start_job_listener(&self) {
        let proxy = self.manager_proxy.clone().unwrap();
        let handle = self.get_thread_handle();
        tokio::spawn(async move {
            let mut stream = proxy.receive_job_removed().await.unwrap();
            while let Some(signal) = stream.next().await {
                let args = match signal.args() {
                    Ok(a) => a,
                    Err(e) => {
                        eprintln!("Failed to get args from signal: {:?}", e);
                        continue;
                    }
                };

                println!("{:?}", args);

                handle.invoke(move |backend| {
                    backend.reload_units();
                });
            }
        });
    }

    #[qslot]
    fn reload_units(&self) {
        let proxy = self.manager_proxy.clone().unwrap();
        let handle = self.get_thread_handle();
        tokio::spawn(async move {
            let units = match common::reload_units(&proxy).await {
                Ok(u) => u,
                Err(e) => {
                    eprintln!("{}", e);
                    return;
                }
            };

            handle.invoke_mut(move |backend| {
                backend.units = Rc::new(RefCell::new(UnitTableModel(units)));
                backend.units_changed();
            });
        });
    }

    #[qslot]
    fn get_unit(&self, row: usize) -> Rc<RefCell<Unit>> {
        Rc::new(RefCell::new(
            self.units.borrow().0.get(row).cloned().unwrap_or_default(),
        ))
    }

    #[qslot]
    fn can_start(&self, row: usize) -> bool {
        self.units
            .borrow()
            .0
            .get(row)
            .is_some_and(|u| u.active_state == "inactive")
    }

    #[qslot]
    fn start_unit(&self, row: usize) {
        let unit = match self.units.borrow().0.get(row) {
            Some(u) => u.clone(),
            None => {
                eprintln!(
                    "Tried to start unit at row {} but it does not exist in units list",
                    row
                );
                return;
            }
        };

        let proxy = self.manager_proxy.clone().unwrap();
        let handle = self.get_thread_handle();
        tokio::spawn(async move {
            if proxy
                .start_unit(unit.name, "replace".to_string())
                .await
                .is_ok()
            {
                handle.invoke(move |backend| {
                    backend.reload_units();
                });
            }
        });
    }

    #[qslot]
    fn can_stop(&self, row: usize) -> bool {
        self.units
            .borrow()
            .0
            .get(row)
            .is_some_and(|u| u.active_state == "active")
    }

    #[qslot]
    fn stop_unit(&self, row: usize) {
        let unit = match self.units.borrow().0.get(row) {
            Some(u) => u.clone(),
            None => {
                eprintln!(
                    "Tried to stop unit at row {} but it does not exist in units list",
                    row
                );
                return;
            }
        };

        let proxy = self.manager_proxy.clone().unwrap();
        let handle = self.get_thread_handle();
        tokio::spawn(async move {
            if proxy
                .stop_unit(unit.name, "replace".to_string())
                .await
                .is_ok()
            {
                handle.invoke(move |backend| {
                    backend.reload_units();
                });
            }
        });
    }

    #[qslot]
    fn restart_unit(&self, row: usize) {
        let unit = match self.units.borrow().0.get(row) {
            Some(u) => u.clone(),
            None => {
                eprintln!(
                    "Tried to restart unit at row {} but it does not exist in units list",
                    row
                );
                return;
            }
        };

        let proxy = self.manager_proxy.clone().unwrap();
        let handle = self.get_thread_handle();
        tokio::spawn(async move {
            if proxy
                .restart_unit(unit.name, "replace".to_string())
                .await
                .is_ok()
            {
                handle.invoke(move |backend| {
                    backend.reload_units();
                });
            }
        });
    }
}

pub fn run() {
    include_bytes_qml!("qml", "qt/qml/services_gui");

    QApp::new()
        .register::<Backend>()
        .load_qml_from_file("qrc:/qt/qml/services_gui/qml/Main.qml")
        .run();
}
