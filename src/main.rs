use laravel::{
    Application,
    inertia::{self, Page, props},
    prelude::*,
};
use serde_json::{Value, json};
use std::{env, process::ExitCode, time::Duration};
use tokio_postgres::Client;
use tokio_postgres_rustls::MakeRustlsConnect;
static WAKE: tokio::sync::Notify = tokio::sync::Notify::const_new();

async fn connect() -> Result<Client, tokio_postgres::Error> {
    let roots = rustls::RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let tls = rustls::ClientConfig::builder_with_provider(
        rustls::crypto::aws_lc_rs::default_provider().into(),
    )
    .with_safe_default_protocol_versions()
    .unwrap()
    .with_root_certificates(roots)
    .with_no_client_auth();
    let (db, connection) = tokio_postgres::connect(
        &env::var("DATABASE_URL").unwrap(),
        MakeRustlsConnect::new(tls),
    )
    .await?;
    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("{e}");
        }
    });
    Ok(db)
}

struct InertiaMiddleware;
impl inertia::Middleware for InertiaMiddleware {}
async fn page() -> Page {
    inertia::render("Calendar", props! {version=>laravel::VERSION})
}
async fn booking(req: Request) -> Response {
    let Ok(x) = req.json::<Value>() else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let token = req
        .header("cookie")
        .unwrap_or("")
        .split(';')
        .find_map(|s| s.trim().strip_prefix("takt="))
        .unwrap_or("")
        .to_owned();
    let db = match connect().await {
        Ok(db) => db,
        Err(e) => {
            eprintln!("{e}");
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        }
    };
    match db
        .query_one("select booking_api($1,$2)", &[&x, &token])
        .await
    {
        Ok(row) => {
            if x["op"] == "book" {
                WAKE.notify_one();
            }
            let mut data: Value = row.get(0);
            let sid = data["token"].take();
            let mut response = Json(data).into_response();
            if sid.is_string() || x["op"] == "logout" {
                let cookie = format!(
                    "takt={}; HttpOnly; SameSite=Strict; Path=/",
                    sid.as_str().unwrap_or("")
                );
                response
                    .headers_mut()
                    .insert("set-cookie", cookie.parse().unwrap());
            }
            response
        }
        Err(e) => {
            eprintln!("{e:?}");
            let msg = e
                .as_db_error()
                .filter(|d| d.code().code() == "P0001")
                .map(|d| d.message())
                .unwrap_or("Проверьте данные");
            (StatusCode::BAD_REQUEST, Json(json!({"error":msg}))).into_response()
        }
    }
}
async fn receiver(req: Request) -> StatusCode {
    let Ok(x) = req.json::<Value>() else {
        return StatusCode::BAD_REQUEST;
    };
    let Ok(db) = connect().await else {
        return StatusCode::SERVICE_UNAVAILABLE;
    };
    match db.execute("insert into received select id,payload from events where payload=$1 on conflict do nothing",&[&x]).await{
  Ok(_)=>{println!("Webhook {x}");StatusCode::OK},Err(_)=>StatusCode::BAD_REQUEST
 }
}
async fn deliver() {
    let url = env::var("WEBHOOK_URL").unwrap_or("http://127.0.0.1:8000/api/demo".into());
    let http = reqwest::Client::new();
    loop {
        if let Ok(db) = connect().await {
            if let Ok(rows) = db
                .query("select payload from events where not sent limit 20", &[])
                .await
            {
                if rows.is_empty() {
                    drop(db);
                    WAKE.notified().await;
                    continue;
                }
                for row in rows {
                    let data: Value = row.get(0);
                    if http
                        .post(&url)
                        .timeout(Duration::from_secs(3))
                        .json(&data)
                        .send()
                        .await
                        .is_ok_and(|r| r.status().is_success())
                    {
                        let _ = db
                            .execute("update events set sent=true where payload=$1", &[&data])
                            .await;
                    }
                }
            }
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}
fn web(r: &mut Router) {
    r.get("/", page);
    r.get("/admin", page);
    r.get("/client", page);
    r.get("/c/{id}", page);
}
fn api(r: &mut Router) {
    r.post("/booking", booking);
    r.post("/demo", receiver);
    r.get("/version", async || {
        Json(json!({"laravel":laravel::VERSION}))
    });
}
fn main() -> ExitCode {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        connect()
            .await
            .unwrap()
            .batch_execute(include_str!("../schema.sql"))
            .await
            .unwrap()
    });
    runtime.spawn(deliver());
    Application::configure()
        .with_middleware(|m, _| {
            m.web(|w| {
                w.append(inertia::middleware(InertiaMiddleware));
            });
        })
        .with_routing(|routes, _| {
            routes.web(web).api(api).health("/up");
        })
        .run()
}
