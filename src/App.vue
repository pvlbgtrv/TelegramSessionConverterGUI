<script setup lang="ts">
import { computed, ref } from "vue";
import { getCurrentWindow } from "@tauri-apps/api/window";
import HomePage from "./components/HomePage.vue";
import AuthKeyConversionPage from "./components/AuthKeyConversionPage.vue";
import PyrogramConversionPage from "./components/PyrogramConversionPage.vue";
import PyrogramStringConversionPage from "./components/PyrogramStringConversionPage.vue";
import TelethonConversionPage from "./components/TelethonConversionPage.vue";
import TelethonStringConversionPage from "./components/TelethonStringConversionPage.vue";
import TdataConversionPage from "./components/TdataConversionPage.vue";
import type { ConversionTarget as TdataConversionTarget } from "./conversionTargets";

type Page =
  | "home"
  | "tdata-conversion"
  | "telethon-conversion"
  | "telethon-string-conversion"
  | "pyrogram-conversion"
  | "pyrogram-string-conversion"
  | "auth-key-conversion";
type AuthKeyConversionTarget = TdataConversionTarget | "tdata-folder";
type TelethonConversionTarget =
  | Exclude<TdataConversionTarget, "json-file" | "telethon-session">
  | "tdata-folder";
type TelethonStringConversionTarget =
  | Exclude<TdataConversionTarget, "json-file" | "telethon-string-session">
  | "tdata-folder";
type PyrogramConversionTarget =
  | Exclude<TdataConversionTarget, "json-file" | "pyrogram-session">
  | "tdata-folder";
type PyrogramStringConversionTarget =
  | Exclude<TdataConversionTarget, "json-file" | "pyrogram-string-session">
  | "tdata-folder";

const appWindow = getCurrentWindow();
const currentPage = ref<Page>("home");
const selectedTarget = ref<TdataConversionTarget>("json-file");
const tdataPath = ref("");
const telethonSelectedTarget = ref<TelethonConversionTarget>(
  "telethon-string-session",
);
const telethonSessionPath = ref("");
const telethonUserId = ref("");
const telethonStringSelectedTarget =
  ref<TelethonStringConversionTarget>("telethon-session");
const telethonStringValue = ref("");
const telethonStringUserId = ref("");
const pyrogramSelectedTarget =
  ref<PyrogramConversionTarget>("telethon-session");
const pyrogramSessionPath = ref("");
const pyrogramStringSelectedTarget =
  ref<PyrogramStringConversionTarget>("telethon-session");
const pyrogramStringValue = ref("");
const authKeySelectedTarget = ref<AuthKeyConversionTarget>("telethon-session");
const authKeyDcId = ref("2");
const authKeyHex = ref("");
const authKeyUserId = ref("");

const currentModeLabel = computed(() => {
  switch (currentPage.value) {
    case "tdata-conversion":
      return "From TDATA";
    case "telethon-conversion":
      return "From Telethon.session";
    case "telethon-string-conversion":
      return "From Telethon StringSession";
    case "pyrogram-conversion":
      return "From Pyrogram.session";
    case "pyrogram-string-conversion":
      return "From Pyrogram session_string";
    case "auth-key-conversion":
      return "From Auth Key";
    default:
      return "Select Conversion Mode";
  }
});

function openTdataConversionPage() {
  currentPage.value = "tdata-conversion";
}

function openTelethonConversionPage() {
  currentPage.value = "telethon-conversion";
}

function openTelethonStringConversionPage() {
  currentPage.value = "telethon-string-conversion";
}

function openPyrogramConversionPage() {
  currentPage.value = "pyrogram-conversion";
}

function openPyrogramStringConversionPage() {
  currentPage.value = "pyrogram-string-conversion";
}

function openAuthKeyConversionPage() {
  currentPage.value = "auth-key-conversion";
}

function openHomePage() {
  currentPage.value = "home";
}

async function minimizeWindow() {
  try {
    await appWindow.minimize();
  } catch (error) {
    console.error("Failed to minimize the window", error);
  }
}

async function toggleMaximizeWindow() {
  try {
    await appWindow.toggleMaximize();
  } catch (error) {
    console.error("Failed to resize the window", error);
  }
}

async function closeWindow() {
  try {
    await appWindow.close();
  } catch (error) {
    console.error("Failed to close the window", error);
  }
}
</script>

<template>
  <div
    style="
      width: 100vw;
      height: 100vh;
      box-sizing: border-box;
      overflow: hidden;
    "
  >
    <div
      class="window"
      style="
        width: 100%;
        height: 100vh;
        display: flex;
        flex-direction: column;
        box-sizing: border-box;
        margin: 0;
        overflow: hidden;
      "
    >
      <header
        class="title-bar"
        data-tauri-drag-region
        style="app-region: drag; -webkit-app-region: drag; user-select: none"
      >
        <div
          class="title-bar-text"
          data-tauri-drag-region
          style="app-region: drag; -webkit-app-region: drag"
        >
          Telegram Session Converter GUI
        </div>

        <div
          class="title-bar-controls"
          style="app-region: no-drag; -webkit-app-region: no-drag"
        >
          <button
            type="button"
            aria-label="Minimize"
            title="Minimize"
            style="app-region: no-drag; -webkit-app-region: no-drag"
            @click.stop.prevent="minimizeWindow"
          ></button>
          <button
            type="button"
            aria-label="Maximize"
            title="Maximize"
            style="app-region: no-drag; -webkit-app-region: no-drag"
            @click.stop.prevent="toggleMaximizeWindow"
          ></button>
          <button
            type="button"
            aria-label="Close"
            title="Close"
            style="app-region: no-drag; -webkit-app-region: no-drag"
            @click.stop.prevent="closeWindow"
          ></button>
        </div>
      </header>

      <div class="window-body" style="flex: 1; min-height: 0; overflow: auto">
        <HomePage
          v-if="currentPage === 'home'"
          @open-tdata-conversion="openTdataConversionPage"
          @open-telethon-conversion="openTelethonConversionPage"
          @open-telethon-string-conversion="openTelethonStringConversionPage"
          @open-pyrogram-conversion="openPyrogramConversionPage"
          @open-pyrogram-string-conversion="openPyrogramStringConversionPage"
          @open-auth-key-conversion="openAuthKeyConversionPage"
        />

        <TdataConversionPage
          v-else-if="currentPage === 'tdata-conversion'"
          v-model:selected-target="selectedTarget"
          v-model:tdata-path="tdataPath"
          @go-back="openHomePage"
        />

        <TelethonConversionPage
          v-else-if="currentPage === 'telethon-conversion'"
          v-model:selected-target="telethonSelectedTarget"
          v-model:session-path="telethonSessionPath"
          v-model:user-id="telethonUserId"
          @go-back="openHomePage"
        />

        <TelethonStringConversionPage
          v-else-if="currentPage === 'telethon-string-conversion'"
          v-model:selected-target="telethonStringSelectedTarget"
          v-model:string-session="telethonStringValue"
          v-model:user-id="telethonStringUserId"
          @go-back="openHomePage"
        />

        <PyrogramConversionPage
          v-else-if="currentPage === 'pyrogram-conversion'"
          v-model:selected-target="pyrogramSelectedTarget"
          v-model:session-path="pyrogramSessionPath"
          @go-back="openHomePage"
        />

        <PyrogramStringConversionPage
          v-else-if="currentPage === 'pyrogram-string-conversion'"
          v-model:selected-target="pyrogramStringSelectedTarget"
          v-model:string-session="pyrogramStringValue"
          @go-back="openHomePage"
        />

        <AuthKeyConversionPage
          v-else
          v-model:selected-target="authKeySelectedTarget"
          v-model:dc-id="authKeyDcId"
          v-model:auth-key-hex="authKeyHex"
          v-model:user-id="authKeyUserId"
          @go-back="openHomePage"
        />
      </div>

      <footer class="status-bar">
        <p class="status-bar-field">{{ currentModeLabel }}</p>
        <p class="status-bar-field">
          <a
            href="https://github.com/pvlbgtrv/TelegramSessionConverterGUI"
            target="_blank"
            rel="noreferrer"
          >
            GitHub
          </a>
        </p>
      </footer>
    </div>
  </div>
</template>
