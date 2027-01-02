//! The Termux DSC resources `dscar-termux` runs. Each reaches dpkg, apt,
//! pkg and grun through its `Effects`, which `live` carries out.

pub mod deb;
pub mod glibc_patch;
pub mod live;
pub mod package_list;
