//! Недельное расписание в часовом поясе Москвы и часовые слоты в UTC.

use laravel::{
    Result, abort_with,
    time::{Timestamp, tz::TimeZone},
};
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;

const HOUR: i64 = 3_600_000;
const WINDOW: i64 = 28 * 24 * HOUR;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rule {
    a: u8,
    b: u8,
    cap: u8,
}

pub struct Schedule {
    days: HashMap<String, Rule>,
    zone: TimeZone,
}

impl Schedule {
    pub fn parse(value: &Value) -> Result<Self> {
        // Ключи 0–6 идут от воскресенья до субботы. Отсутствующий день считается выходным.
        let days: HashMap<String, Rule> =
            serde_json::from_value(value.clone()).map_err(|_| abort_with(400, "Проверьте расписание"))?;
        if days.is_empty() {
            return Err(abort_with(400, "Выберите хотя бы один рабочий день"));
        }
        for (day, r) in &days {
            if !matches!(day.as_bytes(), [b'0'..=b'6']) || r.a >= r.b || r.b > 24 || !(1..=100).contains(&r.cap) {
                return Err(abort_with(400, "Проверьте часы и количество мест"));
            }
        }
        Ok(Self {
            days,
            zone: TimeZone::get("Europe/Moscow")?,
        })
    }

    /// Возвращает вместимость целого часа строго в пределах следующих 28 дней.
    pub fn capacity(&self, ms: i64, now: i64) -> usize {
        if ms % HOUR != 0 || ms <= now || ms >= now + WINDOW {
            return 0;
        }
        let Ok(start) = Timestamp::from_millisecond(ms) else {
            return 0;
        };
        let local = start.to_zoned_datetime(self.zone.clone());
        let day = local.weekday().to_sunday_zero_offset().to_string();
        // Верхняя граница рабочего интервала исключена. Значение 24 обозначает конец суток.
        self.days
            .get(&day)
            .filter(|r| (r.a..r.b).contains(&(local.hour() as u8)))
            .map_or(0, |r| usize::from(r.cap))
    }

    /// Возвращает начало слота в миллисекундах UTC, остаток мест и общую вместимость.
    pub fn slots(&self, now: i64, counts: &HashMap<i64, usize>) -> Vec<[i64; 3]> {
        (1..=28 * 24)
            .filter_map(|i| {
                let ms = (now / HOUR + i) * HOUR;
                let cap = self.capacity(ms, now);
                let remaining = cap.saturating_sub(counts.get(&ms).copied().unwrap_or_default());
                // Заполненный слот остаётся в календаре с нулём свободных мест.
                (cap > 0).then_some([ms, remaining as i64, cap as i64])
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn uses_moscow_weekday_and_excludes_closing_hour() {
        let week = Schedule::parse(&json!({"0":{"a":0,"b":2,"cap":3}})).unwrap();
        // В субботу в 21:00 UTC в Москве уже воскресенье.
        let midnight = "2026-12-26T21:00:00Z".parse::<Timestamp>().unwrap().as_millisecond();
        let now = midnight - HOUR;
        assert_eq!(week.capacity(midnight, now), 3);
        assert_eq!(week.capacity(midnight + HOUR, now), 3);
        assert_eq!(week.capacity(midnight + 2 * HOUR, now), 0);
        assert_eq!(week.capacity(midnight + 1, now), 0);
        assert_eq!(week.capacity(midnight, midnight), 0);
        assert_eq!(week.capacity(midnight, midnight - WINDOW), 0);
        let slots = week.slots(now, &HashMap::from([(midnight, 2)]));
        assert_eq!(slots[0], [midnight, 1, 3]);
    }

    #[test]
    fn rejects_invalid_rules() {
        for value in [
            json!({}),
            json!({"7":{"a":0,"b":2,"cap":1}}),
            json!({"1":{"a":9,"b":9,"cap":1}}),
            json!({"2":{"a":9,"b":18,"cap":101}}),
        ] {
            assert!(Schedule::parse(&value).is_err());
        }
    }
}
