use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct GroupPermissionDetail {
    pub lk_id: i32,
    pub mn_name: String,
    pub mn_seq: u8,
    pub mn_desc: String,
    pub mn_func: String,
    pub mn_exec_file: String,
    pub can_access: String,
}
