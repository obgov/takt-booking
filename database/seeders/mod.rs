use laravel::db::{self, seeder, values};
use serde_json::{Value, json};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // Повторный запуск сидера сохраняет настройки уже существующего демо-календаря.
    let schedule: Value = (1..=6)
        .map(|d| (d.to_string(), json!({"a":9,"b":19,"cap":1})))
        .collect();
    db::table("calendars")
        .insert_or_ignore([values! {slug:"forma",owner:"demo",title:"Студия Форма",schedule:schedule}])
        .await?;
    Ok(())
}
