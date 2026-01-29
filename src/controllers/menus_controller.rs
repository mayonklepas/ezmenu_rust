use crate::{
    entities::menus_entity::Menus as menus, helpers::http_response as response,
    services::menus_service as serv,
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

#[get("/{pm_name}")]
async fn read_by_id(pm_name: web::Path<String>) -> impl Responder {
    let result = serv::read_by_id(pm_name.into_inner().as_str()).await;

    if result.is_err() {
        return response::failed(result.err().unwrap());
    }
    response::success(result.unwrap())
}

#[post("")]
async fn create(menu: web::Json<menus>) -> impl Responder {
    let result = serv::create(menu.into_inner()).await;

    if result.is_err() {
        return response::failed(result.err().unwrap());
    }
    response::success(serv::read_last().await.unwrap())
}

#[put("/{pm_name}")]
async fn update(menu: web::Json<menus>, pm_name: web::Path<String>) -> impl Responder {
    let result = serv::update(menu.into_inner(), pm_name.into_inner().as_str()).await;

    if result.is_err() {
        return response::failed(result.err().unwrap());
    }
    response::success(serv::read_last().await.unwrap())
}

#[delete("/{pm_name}")]
async fn delete(pm_name: web::Path<String>) -> impl Responder {
    let result = serv::delete(pm_name.into_inner().as_str()).await;

    if result.is_err() {
        return response::failed(result.err().unwrap());
    }
    response::success(serv::read_last().await.unwrap())
}
