use serde::{Serialize, Deserialize};
#[derive(Serialize, Deserialize)]
pub struct Params{
    pub para_id: i32,
    pub para_data1: Option<String>,
    pub para_data2: Option<String>
}