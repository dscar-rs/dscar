//! The filesystem DSC resources `dscar-fs` runs. Each reaches the filesystem
//! through its `Effects`, which `live` carries out.

pub mod file_purge;
pub mod live;
pub mod symlink;
pub mod symlink_list;
