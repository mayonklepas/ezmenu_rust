use std::{any, error::Error, i8, ptr::null};

use actix_web::{HttpResponse, cookie::time::error, http::StatusCode};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct ResponseMessage {
    pub code: u16,
    pub status: String,
    pub message: String,
    pub data: serde_json::Value,
}

pub fn failed(err: anyhow::Error) -> HttpResponse {
    let mut code: u16 = 500;
    let mut error_message: String = err.to_string();
    if error_message.contains("404") {
        code = 404;
        error_message = "Resource not found".to_string();
    }
    eprintln!("{:?}", err);

    HttpResponse::build(StatusCode::from_u16(code).unwrap()).json(ResponseMessage {
        code: code,
        status: "failed".to_string(),
        message: error_message,
        data: serde_json::to_value("{}").unwrap(),
    })
}

pub fn success<T: Serialize>(data: T) -> HttpResponse {
    HttpResponse::build(StatusCode::from_u16(200).unwrap()).json(ResponseMessage {
        code: 200,
        status: "success".to_string(),
        message: "Operation completed successfully".to_string(),
        data: serde_json::to_value(data).unwrap(),
    })
}

pub fn set<T: Serialize>(code: u16, status: &str, message: &str, data: T) -> HttpResponse {
    HttpResponse::build(StatusCode::from_u16(code).unwrap()).json(ResponseMessage {
        code,
        status: status.to_string(),
        message: message.to_string(),
        data: serde_json::to_value(data).unwrap(),
    })
}
