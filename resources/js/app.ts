import { createApp, h } from "vue";
import { createInertiaApp } from "@inertiajs/vue3";
import Calendar from "./Calendar.vue";
import "./style.css";
createInertiaApp({
  resolve: () => Calendar,
  setup({ el, App, props, plugin }) {
    createApp({ render: () => h(App, props) })
      .use(plugin)
      .mount(el!);
  },
});
