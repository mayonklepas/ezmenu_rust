use crate::{
    entities::menus_entity::Menus as menus, helpers::http_response as response,
    services::menus_service as serv,
};
use actix_web::{Responder, delete, get, post, put, web};

#[get("")]
async fn read_all() -> impl Responder {
    match serv::read_all().await {
        Ok(result) => response::success(result),
        Err(err) => response::failed(err),
    }
}

#[get("/{id}")]
async fn read_by_id(mn_name: web::Path<String>, mn_seq: web::Path<u8>) -> impl Responder {
    match serv::read_by_id(&mn_name.into_inner(), mn_seq.into_inner()).await {
        Ok(result) => response::success(result),
        Err(err) => response::failed(err),
    }
}

#[post("")]
async fn create(menu: web::Json<menus>) -> impl Responder {
    match serv::create(menu.into_inner()).await {
        Ok(result) => response::success(result),
        Err(err) => response::failed(err),
    }
}

#[put("/{id}")]
async fn update(
    menu: web::Json<menus>,
    mn_name: web::Path<String>,
    mn_seq: web::Path<u8>,
) -> impl Responder {
    match serv::update(
        menu.into_inner(),
        &mn_name.into_inner(),
        mn_seq.into_inner(),
    )
    .await
    {
        Ok(result) => response::success(result),
        Err(err) => response::failed(err),
    }
}

#[delete("/{id}")]
async fn delete(mn_name: web::Path<String>, mn_seq: web::Path<u8>) -> impl Responder {
    match serv::delete(&mn_name.into_inner(), mn_seq.into_inner()).await {
        Ok(result) => response::success(result),
        Err(err) => response::failed(err),
    }
}
