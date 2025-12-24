use actix_web::{test, App, web};
use sqlx::sqlite::SqlitePoolOptions;
use crate::{handlers, auth, db, models}; 

#[actix_web::test]
async fn test_unauthorized_access() {
    // 1. Setup in-memory DB for testing
    let pool = SqlitePoolOptions::new()
        .connect("sqlite::memory:")
        .await
        .unwrap();
    db::init_db(&pool).await.unwrap();

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .service(web::scope("/api")
                .service(handlers::todos::delete_todo)
            )
    ).await;

    // 2. Mock two users
    let token_a = auth::create_jwt(1, "Alice");
    let token_b = auth::create_jwt(2, "Bob");

    // 3. Manually insert a todo owned by Alice (ID 1)
    sqlx::query("INSERT INTO todos (id, owner_id, title) VALUES (100, 1, 'Alice Secret')")
        .execute(&pool).await.unwrap();

    // 4. Bob tries to delete Alice's todo
    let req = test::TestRequest::delete()
        .uri("/api/todos/100")
        .insert_header(("Authorization", format!("Bearer {}", token_b)))
        .to_request();

    let resp = test::call_service(&app, req).await;

    // 5. ASSERT: It should return 404 (Not Found) or 403 (Forbidden)
    // because Bob's scope shouldn't see Alice's ID 100
    assert_eq!(resp.status(), actix_web::http::StatusCode::NOT_FOUND);
}

#[actix_web::test]
async fn test_full_grievance_flow() {
    let pool = SqlitePoolOptions::new().connect("sqlite::memory:").await.unwrap();
    crate::db::init_db(&pool).await.unwrap();

    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .service(handlers::people::create_person)
            .service(handlers::grievances::create_grievance)
    ).await;

    let token = auth::create_jwt(1, "Alice");

    // 1. Create a Person
    let req = test::TestRequest::post()
        .uri("/people")
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .set_json(models::CreatePersonRequest { name: "John Doe".into() })
        .to_request();
    let resp: models::Person = test::read_body_json(test::call_service(&app, req).await).await;

    // 2. Create Grievance against that Person
    let req = test::TestRequest::post()
        .uri("/grievances")
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .set_json(models::CreateGrievanceRequest {
            title: "Borrowed my mower".into(),
            description: "Still hasn't returned it after 3 weeks.".into(),
            person_ids: vec![resp.id],
        })
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), actix_web::http::StatusCode::CREATED);
}