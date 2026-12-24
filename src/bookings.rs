//! Операции календаря, ограничения бронирования и состав ответа для каждой роли.

use crate::{
    accounts::{self, Account},
    models::{Booking, Calendar, LoginSession, Person},
    schedule::Schedule,
    webhooks,
};
use laravel::{
    Enum, Result, abort_with,
    db::{self, col, values},
    model::create,
    str::Uuid,
    time::Timestamp,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;

#[derive(Clone, Copy, Default, Deserialize, Enum, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Operation {
    Login,
    Logout,
    Save,
    Book,
    Cancel,
    // Пустой или незнакомый op означает чтение календаря для совместимости с клиентом.
    #[default]
    #[serde(other)]
    Read,
}

#[laravel::input]
#[validate(anyone)]
pub(crate) struct BookingRequest {
    op: Option<Operation>,
    pub code: Option<String>,
    pub role: Option<String>,
    pub phone: Option<String>,
    pub name: Option<String>,
    c: Option<String>,
    title: Option<String>,
    schedule: Option<Value>,
    t: Option<i64>,
    id: Option<i32>,
}

impl BookingRequest {
    pub fn operation(&self) -> Operation {
        self.op.unwrap_or_default()
    }
}

#[derive(db::FromRow, Serialize)]
struct ClientBooking {
    id: i32,
    c: String,
    t: i64,
    title: String,
}

#[derive(db::FromRow, Serialize)]
struct Visit {
    id: i32,
    t: i64,
    name: String,
    phone: String,
}

fn require<'a>(account: Option<&'a Account>, role: &str) -> Result<&'a Person> {
    // Операции используют роль сессии. Поле role из запроса учитывается только при входе.
    let account = account.ok_or_else(|| abort_with(400, "Войдите снова"))?;
    if account.role != role {
        let message = if role == "admin" {
            "Войдите как администратор"
        } else {
            "Войдите как клиент"
        };
        return Err(abort_with(400, message));
    }
    Ok(&account.person)
}

async fn save(input: &BookingRequest, owner: &Person) -> Result<()> {
    let title = input.title.as_deref().unwrap_or_default().trim();
    if title.chars().count() > 80 {
        return Err(abort_with(400, "Проверьте название"));
    }
    let title = if title.is_empty() { &owner.fullname } else { title };
    let schedule = input
        .schedule
        .as_ref()
        .ok_or_else(|| abort_with(400, "Проверьте расписание"))?;
    Schedule::parse(schedule)?;
    // Конфликт по owner обновляет существующий календарь и сохраняет его публичный slug.
    db::table("calendars")
        .upsert(
            [values! {owner:&owner.phone,title:title,schedule:schedule}],
            ["owner"],
            ["title", "schedule"],
        )
        .await?;
    Ok(())
}

async fn book(calendar: &Calendar, client: &Person, time: i64, capacity: usize) -> Result<()> {
    if capacity == 0 {
        return Err(abort_with(400, "Время недоступно"));
    }
    let phones = Booking::query()
        .filter(Booking::calendar.eq(&calendar.slug) & Booking::starts_at.eq(time))
        .pluck(Booking::phone)
        .await?;
    // Повторный клик не создаёт ни вторую бронь, ни второй вебхук.
    if phones.contains(&client.phone) {
        return Ok(());
    }
    if phones.len() >= capacity {
        return Err(abort_with(400, "Место уже заняли"));
    }
    let booking = create!(Booking {
        calendar: &calendar.slug,
        phone: &client.phone,
        starts_at: time
    })
    .await?;
    // Во внешний webhook передаём данные события. Имя и телефон клиента остаются в приложении.
    let payload = json!({"id":booking.id,"type":"booking.created","calendar":calendar.slug,
        "start":Timestamp::from_millisecond(time)?.to_string(),"duration":60});
    webhooks::repository::enqueue(booking.id, payload).await
}

async fn client_bookings(phone: &str) -> Result<Vec<ClientBooking>> {
    db::table("bookings as b")
        .join("calendars as k", col("k.slug").eq(col("b.calendar")))
        .select(["b.id", "b.calendar as c", "b.starts_at as t", "k.title"])
        .filter(col("b.phone").eq(phone))
        .order_by("b.starts_at")
        .order_by("b.id")
        .get()
        .await
}

async fn visits(slug: &str, now: i64) -> Result<Vec<Visit>> {
    db::table("bookings as b")
        .join("people as p", col("p.phone").eq(col("b.phone")))
        .select(["b.id", "b.starts_at as t", "p.fullname as name", "p.phone"])
        .filter(col("b.calendar").eq(slug) & col("b.starts_at").gt(now))
        .order_by("b.starts_at")
        .order_by("p.fullname")
        .order_by("b.id")
        .get()
        .await
}

#[derive(db::FromRow)]
struct Occupancy {
    starts_at: i64,
    reserved: i64,
}

async fn occupancy(slug: &str, now: i64) -> Result<HashMap<i64, usize>> {
    let rows = db::table("bookings")
        .select(("starts_at", col("*").count().alias("reserved")))
        .filter(col("calendar").eq(slug) & col("starts_at").gt(now))
        .group_by(["starts_at"])
        .get::<Occupancy>()
        .await?;
    Ok(rows.into_iter().map(|r| (r.starts_at, r.reserved as usize)).collect())
}

/// Фиксирует изменение и запись в очередь вебхуков одной транзакцией Laravel.
pub(crate) async fn handle(input: &BookingRequest, session: Option<LoginSession>) -> Result<(Value, Option<Uuid>)> {
    db::transaction(async |_| execute(input, session).await).await
}

async fn execute(input: &BookingRequest, session: Option<LoginSession>) -> Result<(Value, Option<Uuid>)> {
    let user = accounts::resolve(input, session).await?;
    let account = user.as_ref();
    let op = input.operation();
    if op == Operation::Save {
        save(input, require(account, "admin")?).await?;
    }
    let mine = if let Some(admin) = account.filter(|a| a.role == "admin") {
        Calendar::query()
            .filter(Calendar::owner.eq(&admin.person.phone))
            .value(Calendar::slug)
            .await?
    } else {
        None
    };
    // Сохранение и значение own привязаны к календарю администратора из сессии.
    let requested = input.c.as_deref().unwrap_or("forma");
    let slug = if op == Operation::Save || requested == "own" {
        mine.as_deref().unwrap_or("forma")
    } else {
        requested
    };
    // Блокировка держится до конца транзакции и упорядочивает бронирования и обновления расписания.
    let calendar = if op == Operation::Book {
        require(account, "client")?;
        db::table("calendars")
            .filter(col("slug").eq(slug))
            .lock_for_update()
            .first::<Calendar>()
            .await?
    } else {
        Calendar::query().filter(Calendar::slug.eq(slug)).first().await?
    }
    .ok_or_else(|| abort_with(400, "Календарь не найден"))?;
    let now = laravel::now().timestamp().as_millisecond();
    let schedule = Schedule::parse(&calendar.schedule)?;
    match op {
        Operation::Book => {
            let t = input.t.ok_or_else(|| abort_with(400, "Время недоступно"))?;
            book(&calendar, require(account, "client")?, t, schedule.capacity(t, now)).await?;
        }
        Operation::Cancel => {
            let client = require(account, "client")?;
            let id = input.id.ok_or_else(|| abort_with(400, "Проверьте номер записи"))?;
            // Удаление одним запросом ограничено будущими записями текущего клиента.
            Booking::query()
                .filter(Booking::id.eq(id) & Booking::phone.eq(&client.phone) & Booking::starts_at.gt(now))
                .delete()
                .await?;
        }
        _ => {}
    }

    // Подсчёт нужен для выдачи свободных мест и отката расписания, которое вытесняет будущие записи.
    let counts = occupancy(slug, now).await?;
    if op == Operation::Save && counts.iter().any(|(&t, &n)| n > schedule.capacity(t, now)) {
        return Err(abort_with(400, "Расписание конфликтует с существующими записями"));
    }
    // Публичный slug открывает расписание. Списки записей и контактов зависят от роли и владельца.
    let items = match account.filter(|a| a.role == "client") {
        Some(client) => client_bookings(&client.person.phone).await?,
        None => vec![],
    };
    let upcoming = match &mine {
        Some(id) => visits(id, now).await?,
        None => vec![],
    };
    // Поле token сохраняется для совместимости ответа. Значение токена передаётся отдельно.
    let data = json!({
        "token": null,
        "name": account.map(|a| &a.person.fullname),
        "role": account.map(|a| &a.role),
        "mine": mine,
        "items": items,
        "visits": upcoming,
        "c": {"id": calendar.slug, "title": calendar.title, "schedule": calendar.schedule},
        "slots": schedule.slots(now, &counts)
    });
    Ok((data, user.and_then(|a| a.new_token)))
}
