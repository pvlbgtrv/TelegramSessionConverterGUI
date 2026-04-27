<script setup lang="ts">
import { computed, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import {
  conversionTargetOptions,
  type ConversionTarget as BaseConversionTarget,
} from "../conversionTargets";

type ConversionTarget =
  | Exclude<BaseConversionTarget, "json-file" | "pyrogram-string-session">
  | "tdata-folder"
  | "auth-key-file";
type ConversionState = "idle" | "running" | "success" | "error";
type FileTargetOption = (typeof conversionTargetOptions)[number] & {
  value: Exclude<BaseConversionTarget, "json-file" | "pyrogram-string-session">;
  saveExtension: ".session" | ".txt";
};

type PyrogramStringTargetOption = {
  value: ConversionTarget;
  label: string;
  extensionLabel: string;
  description: string;
  dialogTitle: string;
  defaultPath: string;
  saveExtension: ".session" | ".txt" | "";
  saveFilterName: string;
  invokeCommand: string;
  successLabel: string;
  outputKind: "file" | "directory";
};

const props = defineProps<{
  selectedTarget: ConversionTarget;
  stringSession: string;
}>();

const emit = defineEmits<{
  goBack: [];
  "update:selectedTarget": [value: ConversionTarget];
  "update:stringSession": [value: string];
}>();

function isPyrogramStringTargetOption(
  option: (typeof conversionTargetOptions)[number],
): option is FileTargetOption {
  return option.value !== "json-file" && option.value !== "pyrogram-string-session";
}

const targetOptions = computed<PyrogramStringTargetOption[]>(() => [
  ...conversionTargetOptions.filter(isPyrogramStringTargetOption).map((option) => ({
    value: option.value,
    label: option.label,
    extensionLabel: option.extensionLabel,
    description: option.description,
    dialogTitle: option.dialogTitle,
    defaultPath: option.defaultPath,
    saveExtension: option.saveExtension,
    saveFilterName: option.saveFilterName,
    invokeCommand: `convert_pyrogram_string_session_to_${option.invokeCommand}`,
    successLabel: option.successLabel,
    outputKind: "file" as const,
  })),
  {
    value: "auth-key-file",
    label: "Auth Key",
    extensionLabel: ".txt",
    description: "dc_id, user_id, and auth_key in hex.",
    dialogTitle: "Save Auth Key",
    defaultPath: "auth-key.txt",
    saveExtension: ".txt",
    saveFilterName: "Text",
    invokeCommand: "convert_pyrogram_string_session_to_auth_key",
    successLabel: "Auth Key saved",
    outputKind: "file",
  },
  {
    value: "tdata-folder",
    label: "TDATA",
    extensionLabel: "folder",
    description: "tdata folder for Telegram Desktop.",
    dialogTitle: "Select a folder for TDATA",
    defaultPath: "tdata",
    saveExtension: "",
    saveFilterName: "",
    invokeCommand: "convert_pyrogram_string_session_to_tdata_folder",
    successLabel: "TDATA saved",
    outputKind: "directory",
  },
]);

const isConverting = ref(false);
const conversionState = ref<ConversionState>("idle");
const resultMessage = ref("");
const lastOutputPath = ref("");

const selectedOption = computed(
  () =>
    targetOptions.value.find((option) => option.value === props.selectedTarget) ??
    targetOptions.value[0],
);

const statusLabel = computed(() => {
  switch (conversionState.value) {
    case "running":
      return "Converting";
    case "success":
      return "Success";
    case "error":
      return "Error";
    default:
      return "Ready";
  }
});

const progressWidth = computed(() => {
  switch (conversionState.value) {
    case "running":
      return "45%";
    case "success":
      return "100%";
    case "error":
      return "100%";
    default:
      return "0%";
  }
});

const progressLabel = computed(() => {
  switch (conversionState.value) {
    case "running":
      return "45%";
    case "success":
      return "100%";
    case "error":
      return "100%";
    default:
      return "0%";
  }
});

function resetConversionFeedback() {
  conversionState.value = "idle";
  resultMessage.value = "";
}

function selectTarget(target: ConversionTarget) {
  emit("update:selectedTarget", target);
  resetConversionFeedback();
}

async function convertSelectedTarget() {
  resetConversionFeedback();
  lastOutputPath.value = "";

  const normalizedStringSession = props.stringSession.trim();

  if (!normalizedStringSession) {
    conversionState.value = "error";
    resultMessage.value = "paste a pyrogram session_string first";
    return;
  }

  const selectedPath =
    selectedOption.value.outputKind === "directory"
      ? await open({
          directory: true,
          multiple: false,
          title: selectedOption.value.dialogTitle,
        })
      : await save({
          title: selectedOption.value.dialogTitle,
          defaultPath: selectedOption.value.defaultPath,
          filters: [
            {
              name: selectedOption.value.saveFilterName,
              extensions: [selectedOption.value.saveExtension.slice(1)],
            },
          ],
        });

  if (typeof selectedPath !== "string") {
    return;
  }

  const normalizedOutputPath =
    selectedOption.value.outputKind === "directory"
      ? selectedPath
      : normalizeSavePath(
          selectedPath,
          selectedOption.value.saveExtension as ".session" | ".txt",
        );

  isConverting.value = true;
  conversionState.value = "running";
  resultMessage.value = `Preparing ${selectedOption.value.label}.`;
  lastOutputPath.value = normalizedOutputPath;

  try {
    const invokeResult = await invoke<string | void>(selectedOption.value.invokeCommand, {
      stringSession: normalizedStringSession,
      outputPath: normalizedOutputPath,
    });
    const finalOutputPath =
      typeof invokeResult === "string" ? invokeResult : normalizedOutputPath;

    conversionState.value = "success";
    lastOutputPath.value = finalOutputPath;
    resultMessage.value = `${selectedOption.value.successLabel}: ${finalOutputPath}`;
  } catch (error) {
    conversionState.value = "error";
    resultMessage.value =
      typeof error === "string"
        ? error
        : "conversion failed";
  } finally {
    isConverting.value = false;
  }
}

function normalizeSavePath(path: string, extension: ".session" | ".txt") {
  return path.toLowerCase().endsWith(extension) ? path : `${path}${extension}`;
}
</script>

<template>
  <main>
    <section class="field-row" style="justify-content: space-between; align-items: flex-start">
      <div>
        <p style="margin: 0 0 8px"><strong>Conversion from Pyrogram session_string</strong></p>
        <p>
          Paste a <code>Pyrogram session_string</code>, then choose the output format.
          <code>user_id</code> will be read from the string itself.
        </p>
      </div>

      <button type="button" :disabled="isConverting" @click="$emit('goBack')">Back</button>
    </section>

    <div style="display: flex; gap: 8px; flex-wrap: wrap; align-items: flex-start">
      <form @submit.prevent="convertSelectedTarget" style="flex: 1 1 560px">
        <fieldset>
          <legend>Source</legend>

          <div class="field-row-stacked" style="width: 100%">
            <label for="pyrogram-string-session">Pyrogram session_string</label>
            <textarea
              id="pyrogram-string-session"
              rows="6"
              :value="props.stringSession"
              style="width: 100%"
              placeholder="Paste the session_string"
              @input="
                emit(
                  'update:stringSession',
                  ($event.target as HTMLTextAreaElement).value,
                )
              "
            />
          </div>

          <div class="field-border" style="padding: 8px; margin-top: 8px">
            This mode does not require extra fields:
            <code>dc_id</code>, <code>auth_key</code>, and
            <code>user_id</code> are extracted from the string.
          </div>
        </fieldset>

        <fieldset style="margin-top: 12px">
          <legend>Output Format</legend>

          <div
            v-for="option in targetOptions"
            :key="option.value"
            class="field-row"
            style="align-items: flex-start"
          >
            <input
              :id="`pyrogram-string-target-${option.value}`"
              type="radio"
              name="conversion-target"
              :checked="option.value === props.selectedTarget"
              @change="selectTarget(option.value)"
            />
            <label :for="`pyrogram-string-target-${option.value}`">
              <span style="display: block">
                <strong>{{ option.label }}</strong>
                <template v-if="option.extensionLabel">
                  ({{ option.extensionLabel }})
                </template>
              </span>
              <span style="display: block; margin-top: 2px">
                {{ option.description }}
              </span>
            </label>
          </div>
        </fieldset>

        <section class="field-row" style="justify-content: flex-end; margin-top: 12px">
          <button class="default" type="submit" :disabled="isConverting">
            {{ isConverting ? "Converting..." : "Convert" }}
          </button>
        </section>
      </form>

      <div style="flex: 0 1 320px; min-width: 280px">
        <fieldset>
          <legend>Summary</legend>

          <div class="sunken-panel" style="padding: 0; overflow: auto">
            <table style="width: 100%">
              <thead>
                <tr>
                  <th>Field</th>
                  <th>Value</th>
                </tr>
              </thead>
              <tbody>
                <tr>
                  <td>Source</td>
                  <td><code>Pyrogram session_string</code></td>
                </tr>
                <tr>
                  <td>Format</td>
                  <td>{{ selectedOption.label }}</td>
                </tr>
                <tr>
                  <td>Extension</td>
                  <td>
                    {{
                      selectedOption.outputKind === "directory"
                        ? "folder"
                        : selectedOption.saveExtension
                    }}
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
        </fieldset>

        <fieldset style="margin-top: 12px">
          <legend>Status</legend>

          <div class="status-bar">
            <p class="status-bar-field">{{ statusLabel }}</p>
            <p class="status-bar-field">{{ progressLabel }}</p>
          </div>

          <div class="progress-indicator segmented" style="margin-top: 8px">
            <span class="progress-indicator-bar" :style="{ width: progressWidth }"></span>
          </div>

          <div class="field-border" style="padding: 8px; margin-top: 8px">
            {{
              resultMessage ||
              "Ready to start. Conversion progress will appear here after launch."
            }}
          </div>

          <div v-if="lastOutputPath" class="field-border" style="padding: 8px; margin-top: 8px">
            Output: <code>{{ lastOutputPath }}</code>
          </div>
        </fieldset>
      </div>
    </div>
  </main>
</template>
