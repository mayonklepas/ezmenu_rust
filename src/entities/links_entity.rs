use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct Links{
    pub id: Option<i32>,
    pub lk_us_name: String,
    pub lk_mn_name: String,
    pub lk_mn_seq: u8,
    pub lk_type: Option<u8>,
   
}