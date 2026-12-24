use laravel::db::{self, Transaction, values};
use serde_json::{Value, json};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if !tx.schema().has_table("calendars").await? {
        tx.schema()
            .create("calendars", |t| {
                t.increments("id");
                t.string("slug")
                    .unique()
                    .default(db::raw!("gen_random_uuid()::text"));
                t.string("owner").unique();
                t.string("title");
                t.jsonb("schedule");
            })
            .await?;
    }
    if !tx.schema().has_table("bookings").await? {
        tx.schema()
            .create("bookings", |t| {
                t.increments("id");
                t.string("calendar");
                t.big_integer("starts_at");
                t.string("phone");
                t.foreign(["calendar"]).references("calendars", ["slug"]);
                t.foreign(["phone"]).references("people", ["phone"]);
                t.unique(["calendar", "starts_at", "phone"]);
                t.index(["phone", "starts_at"]);
            })
            .await?;
    }
    let schedule: Value = (1..=6)
        .map(|d| (d.to_string(), json!({"a":9,"b":19,"cap":1})))
        .collect();
    db::table("calendars")
        .insert_or_ignore([
            values! {slug:"forma", owner:"demo", title:"Студия Форма",schedule:schedule},
        ])
        .await?;
    Ok(())
}
