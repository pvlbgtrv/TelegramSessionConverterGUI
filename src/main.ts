import "98.css";
import { createApp } from "vue";
import App from "./App.vue";

document.documentElement.style.height = "100%";
document.body.style.margin = "0";
document.body.style.height = "100vh";
document.body.style.overflow = "hidden";
document.body.style.background = "#c0c0c0";
document.getElementById("app")?.setAttribute(
  "style",
  "height: 100vh; width: 100vw; overflow: hidden;",
);

createApp(App).mount("#app");
