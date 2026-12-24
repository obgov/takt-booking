<script setup lang="ts">
import { ref, computed, onMounted, nextTick } from "vue";
type Rule = { a: number; b: number; cap: number };
type Data = {
  role?: "client" | "admin";
  name?: string;
  mine?: string;
  c: { id: string; title: string; schedule: Record<string, Rule> };
  visits: { id: string; name: string; phone: string; t: number }[];
  slots: number[][];
  items: { id: string; title: string; c: string; t: number }[];
};
const data = ref<Data>(),
  loadFailed = ref(false),
  view = ref("calendar"),
  day = ref(0),
  slot = ref(0),
  offset = ref(0),
  msg = ref(""),
  error = ref(""),
  modal = ref<HTMLDialogElement>();
const user = ref({ name: "", phone: "", code: "" }),
  title = ref("");
const weekdays =
  "Понедельник Вторник Среда Четверг Пятница Суббота Воскресенье".split(" ");
function week(plan?: Record<string, Rule>) {
  return weekdays.map((label, i) => {
    const key = String((i + 1) % 7),
      r = plan?.[key];
    return {
      key,
      label,
      enabled: plan ? !!r : i < 5,
      a: r?.a ?? 9,
      b: r?.b ?? 18,
      group: (r?.cap ?? 1) > 1,
      cap: Math.max(2, r?.cap ?? 2),
    };
  });
}
const rows = ref(week());
const capacity = computed(() => times.value?.[0]?.[2] ?? 1);
const url = computed(() => location.origin + "/c/" + data.value?.mine);
const format = (t: number, o: Intl.DateTimeFormatOptions) =>
  new Date(t).toLocaleString("ru", { timeZone: "Europe/Moscow", ...o });
const date = (t: number) => format(t, { day: "numeric", month: "long" }),
  time = (t: number) => format(t, { hour: "2-digit", minute: "2-digit" });
const days = computed(() =>
  Array.from(new Map(data.value?.slots.map(([t]) => [date(t), t])).values()),
);
const times = computed(() =>
  data.value?.slots.filter(([t]) => date(t) === date(day.value)),
);
let timer: number,
  target = ref("calendar"),
  c = location.pathname.split("/")[2] || "forma";
function toast(text: string) {
  msg.value = text;
  clearTimeout(timer);
  timer = window.setTimeout(() => (msg.value = ""), 3500);
}
async function call(op = "", args = {}) {
  try {
    const res = await fetch("/api/booking", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        op,
        c: location.pathname === "/admin" ? "own" : c,
        ...args,
      }),
    });
    const v = await res.json();
    if (!res.ok) throw Error(v.error || "Ошибка запроса");
    data.value = v;
    c = v.c.id;
    if (!days.value.includes(day.value)) day.value = days.value[0];
    return true;
  } catch (e) {
    const text = e instanceof Error ? e.message : "Ошибка соединения";
    if (modal.value?.open) error.value = text;
    else toast(text);
    return false;
  }
}
onMounted(async () => {
  if (!(await call())) {
    loadFailed.value = true;
    return;
  }
  if (location.pathname === "/admin") await action("admin");
  if (location.pathname === "/client") await action("items");
});
function shift(n: number) {
  offset.value += n;
  day.value = days.value[offset.value];
  slot.value = 0;
}
async function go(p: string, id?: string) {
  if (id) {
    location.href = "/c/" + id;
    return;
  }
  if (p === "admin") {
    title.value = data.value?.mine ? data.value.c.title : "";
    rows.value = week(data.value?.mine ? data.value.c.schedule : undefined);
  }
  if (p === "items") history.replaceState(null, "", "/client");
  view.value = p;
  shift(-offset.value);
}
async function action(p: string) {
  if (data.value?.role !== (p === "admin" ? "admin" : "client")) {
    target.value = p;
    error.value = "";
    await nextTick();
    modal.value?.showModal();
    return;
  }
  if (p === "book") {
    if (await call("book", { t: slot.value })) {
      go("items");
      toast("Вы записаны");
    } else {
      slot.value = 0;
      await call();
    }
  } else if (p !== "login") await go(p);
}
async function login() {
  if (
    await call("login", {
      ...user.value,
      role: target.value === "admin" ? "admin" : "client",
    })
  ) {
    modal.value?.close();
    user.value = { phone: "", name: "", code: "" };
    await action(target.value);
  }
}
async function save() {
  const schedule = Object.fromEntries(
    rows.value
      .filter((r) => r.enabled)
      .map((r) => [r.key, { a: r.a, b: r.b, cap: r.group ? r.cap : 1 }]),
  );
  if (rows.value.some((r) => r.enabled && r.b <= r.a))
    return toast("Окончание рабочего дня должно быть позже начала");
  if (await call("save", { title: title.value, schedule })) {
    await go("admin");
    toast("Календарь опубликован");
  }
}
const locationPathAdmin = location.pathname === "/admin";
function openPath(path: string) {
  location.href = path;
}
async function logout() {
  if (await call("logout", { c: "forma" })) openPath("/");
}
async function showVisits() {
  if (await call()) view.value = "visits";
}
async function copy() {
  await navigator.clipboard.writeText(url.value);
  toast("Ссылка скопирована");
}
async function cancel(id: string) {
  if (await call("cancel", { id })) toast("Запись отменена");
}
</script>
<template>
  <template v-if="data">
    <header>
      <nav>
        <strong @click="go('calendar', 'forma')">Такт</strong>
        <template v-if="locationPathAdmin && data.role === 'admin'">
          <button :class="{ active: view === 'admin' }" @click="view = 'admin'">
            Расписание
          </button>
          <button :class="{ active: view === 'visits' }" @click="showVisits">
            Записи клиентов
          </button>
        </template>
        <template v-else>
          <button
            :class="{ active: view === 'calendar' }"
            @click="go('calendar', data.c.id)"
          >
            Онлайн-запись
          </button>
          <button
            v-if="data.role === 'client'"
            :class="{ active: view === 'items' }"
            @click="action('items')"
          >
            Мои записи
          </button>
          <button v-if="!data.role" class="right" @click="openPath('/admin')">
            Вход для администратора
          </button>
          <button v-if="!data.role" class="on" @click="action('items')">
            Вход для клиента
          </button>
          <button v-if="data.role === 'admin'" @click="openPath('/admin')">
            Кабинет администратора
          </button>
        </template>
        <template v-if="data.name">
          <small class="right"
            >{{ data.role === "admin" ? "Администратор" : "Клиент" }} ·
            {{ data.name }}</small
          >
          <button @click="logout">Выйти</button>
        </template>
      </nav>
    </header>
    <main>
      <template v-if="view === 'items'"
        ><h1>Мои записи</h1>
        <div v-if="!data.items.length" class="box">У вас пока нет записей</div>
        <div class="box row" v-for="r in data.items" :key="r.id">
          <b>{{ r.title }}</b> · {{ date(r.t) }}, {{ time(r.t) }} МСК<button
            class="right"
            @click="go('calendar', r.c)"
          >
            Календарь</button
          ><button v-if="r.t > Date.now()" @click="cancel(r.id)">
            Отменить</button
          ><small v-else>Завершено</small>
        </div>
      </template>
      <template v-else-if="view === 'visits'">
        <h1>Записи клиентов</h1>
        <div class="box" v-if="!data.visits.length">
          Предстоящих записей пока нет
        </div>
        <div class="box row" v-for="visit in data.visits" :key="visit.id">
          <b>{{ date(visit.t) }}, {{ time(visit.t) }} МСК</b> · {{ visit.name }}
          <a class="right" :href="'tel:+' + visit.phone">+{{ visit.phone }}</a>
        </div>
      </template>
      <template v-else-if="view === 'admin'"
        ><h1>Расписание</h1>
        <div class="box row" v-if="data.mine">
          <a :href="url">{{ url }}</a><button class="right" @click="copy">
            Скопировать ссылку
          </button>
        </div>
        <form class="box" @submit.prevent="save">
          Название бизнеса<input
            v-model="title"
            maxlength="80"
            placeholder="Необязательно"
          />
          <h2>Рабочая неделя</h2>
          <div class="weekday headings">
            <span>День недели</span><span>С (МСК)</span><span>До (МСК)</span
            ><span>Формат записи</span><span>Мест</span>
          </div>
          <div v-for="r in rows" :key="r.key" class="weekday">
            <label
              ><input type="checkbox" v-model="r.enabled" />{{ r.label }}</label
            >
            <template v-if="r.enabled">
              <select v-model="r.a" :aria-label="r.label + ' с'">
                <option v-for="h in 24" :value="h - 1">
                  {{ String(h - 1).padStart(2, "0") }}:00
                </option>
              </select>
              <select v-model="r.b" :aria-label="r.label + ' до'">
                <option v-for="h in 24" :value="h" :disabled="h <= r.a">
                  {{ String(h).padStart(2, "0") }}:00
                </option>
              </select>
              <select v-model="r.group" :aria-label="r.label + ' формат'">
                <option :value="false">Индивидуальный</option>
                <option :value="true">Групповой</option>
              </select>
              <input
                v-if="r.group"
                type="number"
                min="2"
                max="100"
                required
                v-model="r.cap"
                :aria-label="r.label + ' мест'"
              />
              <span v-else class="single">1</span>
            </template>
            <small v-else>Выходной</small>
          </div>
          <div class="actions"></div>
          <button class="on">Сохранить расписание</button>　<small
            >Каждая запись длится 60 минут</small
          >
        </form>
      </template>
      <template v-else>
        <div class="hero">
          <div class="art">
            <i
              v-for="i in 26"
              :style="{
                left: i * 9 + 'px',
                borderColor: 'hsl(' + (244 + i * 2) + ' 95% 78%)',
              }"
            ></i>
          </div>
          <small>ОНЛАЙН-ЗАПИСЬ</small>
          <h1 class="relative max-w-[540px]">{{ data.c.title }}</h1>
          ◷　60 минут　 ·　
          {{
            capacity === 1
              ? "Индивидуальная запись"
              : "Группа до " + capacity + " чел."
          }}　 ·　 Москва (UTC+3)
        </div>
        <div class="box">
          <div class="row">
            <h2 style="margin: 0">Выберите дату</h2>
            <small>{{
              format(day, { month: "long", year: "numeric" })
            }}</small><button
              class="right"
              @click="shift(-7)"
              :disabled="!offset"
            >
              ←</button
            ><button @click="shift(7)" :disabled="offset + 7 >= days.length">
              →
            </button>
          </div>
          <div class="grid">
            <button
              v-for="t in days.slice(offset, offset + 7)"
              :class="{ on: day === t }"
              @click="
                day = t;
                slot = 0;
              "
            >
              {{ format(t, { weekday: "short" })
              }}<b>{{ format(t, { day: "numeric" }) }}</b>
            </button>
          </div>
          <h2>Доступное время · {{ date(day) }}</h2>
          <div class="grid">
            <button
              v-for="[t, n] in times"
              :disabled="!n"
              :class="{ on: slot === t }"
              @click="slot = t"
            >
              {{ time(t) }}<span v-if="capacity > 1">Мест: {{ n }}</span>
            </button>
          </div>
          <div class="row foot">
            <b v-if="slot"
              >{{ date(slot) }}, {{ time(slot) }} —
              {{ time(slot + 3600000) }}</b
            ><small v-else>Выберите время, чтобы продолжить</small
            ><button class="on right" :disabled="!slot" @click="action('book')">
              {{ data.role === "admin" ? "Войти как клиент" : "Записаться　→" }}
            </button>
          </div>
        </div>
      </template>
    </main>
    <dialog ref="modal" @cancel="target !== 'book' && openPath('/')">
      <form @submit.prevent="login">
        <h2>
          {{
            target === "book"
              ? "Запись на " + date(slot) + ", " + time(slot)
              : target === "admin"
                ? "Вход для администратора"
                : "Вход в кабинет клиента"
          }}
        </h2>
        <label
          >Имя и фамилия<input
            name="name"
            v-model="user.name"
            placeholder="Для первого входа" /></label
        ><label
          >Телефон<input
            name="phone"
            v-model="user.phone"
            required
            placeholder="+7 900 000 00 01" /></label
        >Код подтверждения · для демо 0000<input
          required
          name="code"
          maxlength="4"
          v-model="user.code"
        />
        <p style="color: #ba3455">{{ error }}</p>
        <div class="row">
          <button
            type="button"
            @click="target === 'book' ? modal?.close() : openPath('/')"
          >
            Назад</button
          ><button class="on">Продолжить</button>
        </div>
      </form>
    </dialog>
  </template>
  <div id="toast">{{ msg }}</div>
  <main v-if="loadFailed">
    <button @click="go('calendar', 'forma')">Открыть демо-календарь</button>
  </main>
</template>
