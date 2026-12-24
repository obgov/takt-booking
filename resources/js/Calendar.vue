<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
type Cal = {
  id: string;
  title: string;
  a: number;
  b: number;
  days: string;
  cap: number;
};
type Data = {
  name?: string;
  mine?: string;
  c: Cal;
  slots: number[][];
  items: { id: string; title: string; c: string; t: number }[];
};
const data = ref<Data>(),
  view = ref("calendar"),
  day = ref(0),
  slot = ref(0),
  offset = ref(0),
  msg = ref(""),
  error = ref(""),
  modal = ref<HTMLDialogElement>();
const user = ref({ name: "", phone: "", code: "" }),
  config = ref({
    title: "",
    days: ["1", "2", "3", "4", "5"],
    a: 9,
    b: 18,
    cap: 2,
    group: false,
  });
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
  target = "calendar",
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
      body: JSON.stringify({ op, c, ...args }),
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
onMounted(() => call());
function shift(n: number) {
  offset.value += n;
  day.value = days.value[offset.value];
  slot.value = 0;
}
async function go(p: string, id?: string) {
  if (p === "admin" && data.value?.mine) id = data.value.mine;
  if (id) {
    const prev = c;
    c = id;
    if (!(await call())) {
      c = prev;
      return;
    }
    history.replaceState(null, "", "/c/" + c);
  }
  if (p === "admin") {
    const k = data.value!.c;
    config.value = data.value?.mine
      ? {
          title: k.title,
          days: k.days.split(""),
          a: k.a,
          b: k.b,
          cap: Math.max(2, k.cap),
          group: k.cap > 1,
        }
      : {
          title: "",
          days: ["1", "2", "3", "4", "5"],
          a: 9,
          b: 18,
          cap: 2,
          group: false,
        };
  }
  view.value = p;
  shift(-offset.value);
}
async function action(p: string) {
  if (!data.value?.name) {
    target = p;
    error.value = "";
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
  if (await call("login", user.value)) {
    modal.value?.close();
    user.value = { phone: "", name: "", code: "" };
    await action(target);
  }
}
async function save() {
  const v = config.value;
  if (
    await call("save", {
      ...v,
      days: v.days.join(""),
      cap: v.group ? v.cap : 1,
    })
  ) {
    await go("admin");
    toast("Календарь опубликован");
  }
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
        <button
          :class="{ active: view === 'calendar' }"
          @click="go('calendar')"
        >
          Онлайн-запись
        </button>
        <button :class="{ active: view === 'items' }" @click="action('items')">
          Мои записи
        </button>
        <button class="right" @click="action('admin')">
          {{ data.mine ? "Мой календарь" : "+ Создать календарь" }}
        </button>
        <template v-if="data.name"
          ><small>{{ data.name }}</small
          ><button @click="call('logout').then(() => go('calendar'))">
            Выйти
          </button></template
        >
        <button v-else class="on" @click="action('login')">Войти</button>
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
      <template v-else-if="view === 'admin'"
        ><h1>Мой календарь</h1>
        <div class="box row" v-if="data.mine">
          <a :href="url">{{ url }}</a
          ><button class="right" @click="copy">Скопировать ссылку</button>
        </div>
        <form class="box" @submit.prevent="save">
          Название бизнеса<input
            v-model="config.title"
            maxlength="80"
            placeholder="Необязательно"
          />
          <h2>Рабочие дни</h2>
          <div class="row">
            <label v-for="(w, i) in 'Пн Вт Ср Чт Пт Сб Вс'.split(' ')"
              ><input
                type="checkbox"
                v-model="config.days"
                :value="String((i + 1) % 7)"
              />{{ w }}</label
            >
          </div>
          <div class="row">
            <label
              >С (МСК)<input
                type="number"
                min="0"
                max="23"
                required
                v-model="config.a" /></label
            ><label
              >До (МСК)<input
                type="number"
                min="1"
                max="24"
                required
                v-model="config.b"
            /></label>
            <label
              >Формат<select v-model="config.group">
                <option :value="false">Индивидуальный</option>
                <option :value="true">Групповой</option>
              </select></label
            >
            <label
              >Участников<input
                type="number"
                min="2"
                max="100"
                required
                v-model="config.cap"
                :disabled="!config.group"
            /></label>
          </div>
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
            data.c.cap === 1
              ? "Индивидуальная запись"
              : "Группа до " + data.c.cap + " чел."
          }}　 ·　 Москва (UTC+3)
        </div>
        <div class="box">
          <div class="row">
            <h2 style="margin: 0">Выберите дату</h2>
            <small>{{ format(day, { month: "long", year: "numeric" }) }}</small
            ><button class="right" @click="shift(-7)" :disabled="!offset">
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
              {{ time(t) }}<span v-if="data.c.cap > 1">Мест: {{ n }}</span>
            </button>
          </div>
          <div class="row foot">
            <b v-if="slot"
              >{{ date(slot) }}, {{ time(slot) }} —
              {{ time(slot + 3600000) }}</b
            ><small v-else>Выберите время, чтобы продолжить</small
            ><button class="on right" :disabled="!slot" @click="action('book')">
              Записаться　→
            </button>
          </div>
        </div>
      </template>
    </main>
    <dialog ref="modal">
      <form @submit.prevent="login">
        <h2>
          {{
            target === "book"
              ? "Запись на " + date(slot) + ", " + time(slot)
              : "Вход по телефону"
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
          <button type="button" @click="modal?.close()">Назад</button
          ><button class="on">Продолжить</button>
        </div>
      </form>
    </dialog>
  </template>
  <div id="toast">{{ msg }}</div>
  <main v-if="!data">
    <button @click="go('calendar', 'forma')">Открыть демо-календарь</button>
  </main>
</template>
