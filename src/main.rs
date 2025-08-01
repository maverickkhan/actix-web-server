use actix_web::{Error, error::ErrorNotFound, App, HttpResponse, HttpServer, Responder, web};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

#[derive(Deserialize, Serialize)]
struct User {
    name: String,
}

#[derive(Deserialize, Serialize)]
struct UserResponse {
    id: i32,
    name: String,
}

type UserDb = Arc<Mutex<HashMap<i32, User>>>;

#[actix_web::get("/")]
async fn index(id: web::Path<i32>) -> impl Responder {
    format!("Hello, Actix-web! with ID: {}", id)
}

#[actix_web::get("/user/{id}")]
async fn get_user(id: web::Path<i32>, db: web::Data<UserDb>) -> Result<impl Responder, Error> {
    let user_id = id.into_inner();
    let db = db.lock().unwrap();
    
    match db.get(&user_id) {
        Some(user) => Ok(HttpResponse::Ok().json(UserResponse {
            id: user_id,
            name: user.name.clone(),
        })),
        None => Err(ErrorNotFound(format!("User with ID {} not found", user_id))),
    }
}

#[actix_web::post("/user")]
async fn create_user(user_data: web::Json<User>, db: web::Data<UserDb>) -> impl Responder {
    let mut db = db.lock().unwrap();
    let new_id = db.keys().max().unwrap_or(&0) + 1;
    let name = user_data.name.clone();
    db.insert(new_id, user_data.into_inner());
    HttpResponse::Created().json(UserResponse {
        id: new_id,
        name: name,
    })
    // let user = user_data.into_inner();
    // Here you would typically save the user to a databa se
    // format!("User created: {}", user.name)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let PORT = 8080;
    println!("Server is running on http://localhost:{}", PORT);

    let user_db: UserDb = Arc::new(Mutex::new(HashMap::<i32, User>::new()));

    HttpServer::new(move || {
        let app_data = web::Data::new(user_db.clone());
        App::new()
            .app_data(app_data)
            .service(index)
            .service(create_user)
            .service(get_user)
    })
    .bind(("127.0.0.1", PORT))?
    .workers(2)
    .run()
    .await
}
