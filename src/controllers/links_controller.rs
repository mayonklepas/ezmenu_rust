use crate::{
    entities::links_entity::Links as links, helpers::http_response as response,
    services::links_service as serv,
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
async fn read_by_id(id: web::Path<i32>) -> impl Responder {
    match serv::read_by_id(id.into_inner()).await {
        Ok(result) => response::success(result),
        Err(err) => response::failed(err),
    }
}

#[post("")]
async fn create(link: web::Json<links>) -> impl Responder {
    match serv::create(link.into_inner()).await {
        Ok(result) => response::success(result),
        Err(err) => response::failed(err),
    }
}

#[put("/{id}")]
async fn update(link: web::Json<links>, id: web::Path<i32>) -> impl Responder {
    match serv::update(link.into_inner(), id.into_inner()).await {
        Ok(result) => response::success(result),
        Err(err) => response::failed(err),
    }
}

#[delete("/{id}")]
async fn delete(id: web::Path<i32>) -> impl Responder {
    match serv::delete(id.into_inner()).await {
        Ok(result) => response::success(result),
        Err(err) => response::failed(err),
    }
}

#[get("/groupmenu/{group_name}")]
async fn read_all_by_group_name(group_name: web::Path<String>) -> impl Responder {
    match serv::read_all_group_by_name(&group_name).await {
        Ok(result) => response::success(result),
        Err(err) => response::failed(err),
    }
}

#[post("/root/{group_name}/{mn_name}")]
async fn addOrDeleteRoot(
    group_name: web::Path<String>,
    mn_name: web::Path<String>,
) -> impl Responder {
    match serv::read_all_group_by_name(&group_name).await {
        Ok(result) => response::success(result),
        Err(err) => response::failed(err),
    }
}
