use crate::{
    entities::users_entity::Users as users, helpers::crypto_fun as crypto,
    helpers::http_response as response, services::users_service as serv,
};
use actix_web::{Responder, delete, get, post, put, web};
use anyhow::anyhow;

#[get("")]
async fn read_all() -> impl Responder {
    match serv::read_all().await {
        Ok(result) => response::success(result),
        Err(err) => response::failed(err),
    }
}

#[get("/{id}")]
async fn read_by_id(us_name: web::Path<String>) -> impl Responder {
    match serv::read_by_name(&us_name.into_inner()).await {
        Ok(result) => response::success(result),
        Err(err) => response::failed(err),
    }
}

#[post("")]
async fn create(user: web::Json<users>) -> impl Responder {
    match serv::create(user.into_inner()).await {
        Ok(result) => response::success(result),
        Err(err) => response::failed(err),
    }
}

#[put("/{id}")]
async fn update(user: web::Json<users>, us_name: web::Path<String>) -> impl Responder {
    match serv::update(user.into_inner(), &us_name.into_inner()).await {
        Ok(result) => response::success(result),
        Err(err) => response::failed(err),
    }
}

#[delete("/{id}")]
async fn delete(us_name: web::Path<String>) -> impl Responder {
    match serv::delete(&us_name.into_inner()).await {
        Ok(result) => response::success(result),
        Err(err) => response::failed(err),
    }
}
