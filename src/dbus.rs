use qtbridge::{QModelItem, qobject};
use zbus::{OwnedObjectPath, proxy};

#[allow(dead_code)]
#[derive(Debug, Default, Clone, PartialEq, QModelItem)]
pub struct Unit {
    pub name: String,
    pub description: String,
    pub load_state: String,
    pub active_state: String,
    pub sub_state: String,
    pub followed_unit: String,
    pub unit_object_path: String,
    pub job_id: u32,
    pub job_type: String,
    pub job_object_path: String,
}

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

#[proxy(
    interface = "org.freedesktop.systemd1.Manager",
    default_service = "org.freedesktop.systemd1",
    default_path = "/org/freedesktop/systemd1"
)]
pub trait Manager {
    async fn list_units(&self) -> zbus::Result<Vec<(
        String,          // Name
        String,          // Description
        String,          // Load state
        String,          // Active state
        String,          // Sub state
        String,          // Followed unit
        OwnedObjectPath, // Unit object path
        u32,             // Job ID
        String,          // Job type
        OwnedObjectPath, // Job object path
    )>>;

    #[zbus(allow_interactive_auth)]
    async fn start_unit(&self, name: String, mode: String) -> zbus::Result<OwnedObjectPath>;

    #[zbus(allow_interactive_auth)]
    async fn stop_unit(&self, name: String, mode: String) -> zbus::Result<OwnedObjectPath>;

    #[zbus(allow_interactive_auth)]
    async fn restart_unit(&self, name: String, mode: String) -> zbus::Result<OwnedObjectPath>;

    #[zbus(signal)]
    async fn job_removed(&self, id: u32, job: OwnedObjectPath, unit: String, result: String) -> zbus::Result<()>;
}
