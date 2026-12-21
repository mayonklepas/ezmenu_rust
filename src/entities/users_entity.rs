use chrono::{NaiveDateTime};
use serde::{Deserialize, Serialize};


#[derive(Serialize, Deserialize)]
pub struct Users{
	pub us_name : String,
	pub us_type : Option<i64>,
	pub us_pass : Option<String>,
	pub us_retry_count : Option<i32>,
	pub us_exp_date : Option<NaiveDateTime>,
	pub us_active : Option<bool>,
	pub us_group_name : Option<String>,
	pub us_single_login : Option<bool>,
	pub us_emp_id : Option<String>,
	pub us_full_name : Option<String>,
	pub us_initial : Option<String>,
	pub us_flag1 : Option<i32>,
	pub us_flag2 : Option<i32>,
	pub us_flag3 : Option<i32>,
	pub us_status1 : Option<i32>,
	pub us_status2 : Option<i32>,
	pub us_status3 : Option<i32>,
	pub us_last_login : Option<NaiveDateTime>
}