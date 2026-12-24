---
name: inertia-frontend
description: Work on Takt's Vue 3, Inertia v3, TypeScript and Tailwind frontend and its Laravel Rust integration.
---

# Inertia with Vue 3

Use the installed `inertia.md` guide from the directory returned by `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs`. Check the Vue adapter installed in package.json for client API details.

- Follow `resources/js/app.ts` for component resolution, `resources/js/pages/Calendar.vue` for page state and `resources/js/style.css` for desktop styling.
- Check `src/routes/` and `src/http/` for web routes, Inertia middleware and JSON responses. Keep the root view in `resources/views/app.html`.
- Use Vue single-file components with typed script setup. Keep server props and client types in sync. Exclude credentials and session tokens from serialized props.
- Preserve the JSON contract of `/api/booking` and handle loading, errors, empty results and successful responses separately.
- Run `npm run types:check` and `npm run build` and verify the desktop calendar, admin schedule, client bookings and direct public calendar links after changes.
