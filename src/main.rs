mod controllers;
mod entities;
mod helpers;
mod repositories;
mod services;

use actix_web::{App, HttpServer, web};
use controllers::links_controller as links;
use controllers::users_controller as users;
use controllers::menus_controller as menus;
use controllers::params_controller as params;

use crate::controllers::params_controller::read_by_key;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .service(
                web::scope("/users")
                    .service(users::read_all)
                    .service(users::read_by_id)
                    .service(users::create)
                    .service(users::update)
                    .service(users::delete),
            )
            .service(
                web::scope("/menu")
                    .service(menus::read_all)
                    .service(menus::read_by_id)
                    .service(menus::create)
                    .service(menus::update)
                    .service(menus::delete),
            )
            .service(
                web::scope("/links")
                    .service(links::read_all)
                    .service(links::read_by_id)
                    .service(links::create)
                    .service(links::update)
                    .service(links::delete),
            )
            .service(
                web::scope("/params")
                    .service(params::read_all)
                    .service(params::read_by_id)
                    .service(params::create)
                    .service(params::update)
                    .service(params::delete)
                    .service(params::read_by_key),
            )
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
