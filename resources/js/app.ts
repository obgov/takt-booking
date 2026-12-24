import { createApp, h } from "vue";
import { createInertiaApp } from "@inertiajs/vue3";
import type { DefineComponent } from "vue";
import "./style.css";
const pages = import.meta.glob<DefineComponent>("./pages/**/*.vue", {
  eager: true,
  import: "default",
});

createInertiaApp({
  resolve: (name) => pages[`./pages/${name}.vue`],
  setup({ el, App, props, plugin }) {
    createApp({ render: () => h(App, props) })
      .use(plugin)
      .mount(el!);
  },
});
