import { createApp } from "vue";
import init from "./pkg/tux_pdf_showcase.js";
import App from "./App.vue";
import "./styles/base.css";

await init();
createApp(App).mount("#app");
