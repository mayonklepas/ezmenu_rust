use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize)]
pub struct Menus {
    pub mn_name: Option<String>,
    pub mn_seq: Option<u8>,
    pub mn_type: Option<i64>,
    pub mn_desc: Option<String>,
    pub mn_exec_file: Option<String>,
    pub mn_func: Option<String>,
    pub mn_param: Option<String>,
    pub mn_icon: Option<String>,
    pub mn_call_type: Option<i64>,
    pub mn_info: Option<String>,
}
