use sqlx::{Connection, PgConnection};

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let mut conn = PgConnection::connect("postgres://postgres:claire10@192.168.1.181/db_test").await?;

    let users: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT username, first_name, last_name FROM tbl_users"
    )
    .fetch_all(&mut conn)
    .await?;

    for (username, first_name, last_name) in users {
        println!("{}:{} {}", username, first_name, last_name);
    }

    Ok(())
}