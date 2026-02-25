use actix_files::Files;
use actix_web::{get, App, HttpServer, Responder, HttpResponse, Error};
use local_ip_address::local_ip;
use std::env;
use sqlx::{MySqlPool, query_as};

#[get("/warehouses")]
async fn warehouses() -> Result<impl Responder, Error> {

    println!("fetch warehouses");

    dotenvy::dotenv().ok();

    let database_url = env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set");

    println!("step 1");

    // Connect to the database
    let pool = MySqlPool::connect(&database_url)
        .await
        .map_err(actix_web::error::ErrorInternalServerError)?;

    println!("step 2");

    let row: Vec<(i64, String, String, String, String, Option<String>, bool)> = 
        query_as("SELECT * FROM warehouse LIMIT 5")
            .fetch_all(&pool)
            .await
            .map_err(actix_web::error::ErrorInternalServerError)?;


    println!("Result: {:?}", row);

    Ok(HttpResponse::Ok().json(row))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    match local_ip() {
        Ok(ip) => println!("Running on: http://{}:8080/", ip),
        Err(e) => eprintln!("Could not get local IP: {}", e),
    }
    HttpServer::new(|| {
        App::new()
            .service(warehouses)
            .service(Files::new("/", "./static").index_file("index.html"))
    })
    .bind("0.0.0.0:8080")? 
    .run()
    .await
}