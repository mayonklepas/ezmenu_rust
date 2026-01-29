use crate::{
    entities::users_entity::Users as users, helpers::http_response as response,
    services::users_service as serv,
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

#[get("/{id}")]
async fn read_by_id(id: web::Path<i32>) -> impl Responder {
    let result = serv::read_by_id(id.into_inner()).await;

    if result.is_err() {
        return response::failed(result.err().unwrap());
    }
    response::success(result.unwrap())
}

#[post("")]
async fn create(user: web::Json<users>) -> impl Responder {
    let result = serv::create(user.into_inner()).await;

    if result.is_err() {
        return response::failed(result.err().unwrap());
    }
    response::success(serv::read_last().await.unwrap())
}

#[put("/{id}")]
async fn update(user: web::Json<users>, id: web::Path<i32>) -> impl Responder {
    let result = serv::update(user.into_inner(), id.into_inner()).await;

    if result.is_err() {
        return response::failed(result.err().unwrap());
    }
    response::success(serv::read_last().await.unwrap())
}

#[delete("/{id}")]
async fn delete(id: web::Path<i32>) -> impl Responder {
    let result = serv::delete(id.into_inner()).await;

    if result.is_err() {
        return response::failed(result.err().unwrap());
    }
    response::success(serv::read_last().await.unwrap())
}
