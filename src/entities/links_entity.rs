use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct Links{
    pub id: i32,
    pub lk_us_name: Option<String>,
    pub lk_mn_name: Option<String>,
    pub lk_mn_seq: Option<i64>,
    pub lk_type: Option<i64>,
   
}