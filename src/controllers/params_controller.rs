use crate::{
    entities::params_entity::Params as params, helpers::http_response as response,
    services::params_service as serv,
};
use actix_web::{Responder, delete, get, post, put, web};

#[get("")]
async fn read_all() -> impl Responder {
    let result = serv::read_all().await;
    if result.is_err() {
        return response::failed(result.err().unwrap());
    }
    response::success(result.unwrap())
}

#[get("/{para_id}")]
async fn read_by_id(para_id: web::Path<i32>) -> impl Responder {
    let result = serv::read_by_id(para_id.into_inner()).await;

    if result.is_err() {
        return response::failed(result.err().unwrap());
    }
    response::success(result.unwrap())
}

#[get("/{para_data1}")]
async fn read_by_key(para_data1: web::Path<String>) -> impl Responder {
    let result = serv::read_by_key(&para_data1.into_inner()).await;

    if result.is_err() {
        return response::failed(result.err().unwrap());
    }
    response::success(result.unwrap())
}

#[post("")]
async fn create(params: web::Json<params>) -> impl Responder {
    let result = serv::create(params.into_inner()).await;

    if result.is_err() {
        return response::failed(result.err().unwrap());
    }
    response::success(serv::read_last().await.unwrap())
}

#[put("/{para_id}")]
async fn update(params: web::Json<params>, para_id: web::Path<i32>) -> impl Responder {
    let result = serv::update(params.into_inner(), para_id.into_inner()).await;

    if result.is_err() {
        return response::failed(result.err().unwrap());
    }
    response::success(serv::read_last().await.unwrap())
}

#[delete("/{para_id}")]
async fn delete(para_id: web::Path<i32>) -> impl Responder {
    let result = serv::delete(para_id.into_inner()).await;

    if result.is_err() {
        return response::failed(result.err().unwrap());
    }
    response::success(serv::read_last().await.unwrap())
}
