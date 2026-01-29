use serde::{Serialize, Deserialize};
#[derive(Serialize, Deserialize)]
pub struct Menus {
    pub pmn_name: String,
    pub mn_seq: u8,
    pub mn_type: Option<u8>,
    pub mn_desc: Option<String>,
    pub mn_exec_file: Option<String>,
    pub mn_func: Option<String>,
    pub mn_param: Option<String>,
    pub mn_icon: Option<String>,
    pub mn_call_type: Option<u8>,
    pub mn_info: Option<String>,
}
