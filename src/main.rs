mod controllers;
mod entities;
mod helpers;
mod repositories;
mod services;

use actix_web::middleware;
use actix_web::middleware::Logger;
use actix_web::{App, HttpServer, web};
use controllers::links_controller as links;
use controllers::menus_controller as menus;
use controllers::params_controller as params;
use controllers::users_controller as users;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    unsafe {
        std::env::set_var("RUST_BACKTRACE", "1");
    }

    //env_logger::init_from_env(env_logger::Env::new().default_filter_or("INFO"));

    HttpServer::new(|| {
        App::new()
            .wrap(Logger::default())
            .service(
                web::scope("/api/users")
                    .service(users::read_all)
                    .service(users::read_by_id)
                    .service(users::create)
                    .service(users::update)
                    .service(users::delete),
            )
            .service(
                web::scope("/api/menu")
                    .service(menus::read_all)
                    .service(menus::read_by_id)
                    .service(menus::create)
                    .service(menus::update)
                    .service(menus::delete),
            )
            .service(
                web::scope("/api/links")
                    .service(links::read_all)
                    .service(links::read_by_id)
                    .service(links::create)
                    .service(links::update)
                    .service(links::delete)
                    .service(links::read_all_by_group_name),
            )
            .service(
                web::scope("/api/params")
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
