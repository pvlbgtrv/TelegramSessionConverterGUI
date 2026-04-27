<script setup lang="ts">
import { computed, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import {
  conversionTargetOptions,
  type ConversionTarget,
} from "../conversionTargets";
type ConversionState = "idle" | "running" | "success" | "error";

const props = defineProps<{
  selectedTarget: ConversionTarget;
  tdataPath: string;
}>();

const emit = defineEmits<{
  goBack: [];
  "update:selectedTarget": [value: ConversionTarget];
  "update:tdataPath": [value: string];
}>();

const targetOptions = conversionTargetOptions.map((option) => ({
  ...option,
  defaultPath:
    option.value === "json-file" ? "tdata-export.json" : option.defaultPath,
  invokeCommand: `convert_tdata_to_${option.invokeCommand}`,
}));

const isConverting = ref(false);
const conversionState = ref<ConversionState>("idle");
const resultMessage = ref("");
const lastOutputPath = ref("");

const selectedOption = computed(
  () =>
    targetOptions.find((option) => option.value === props.selectedTarget) ??
    targetOptions[0],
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

async function pickTdataFolder() {
  resetConversionFeedback();

  const selectedPath = await open({
    directory: true,
    multiple: false,
    title: "Select a tdata folder",
  });

  if (typeof selectedPath === "string") {
    emit("update:tdataPath", selectedPath);
    lastOutputPath.value = "";
  }
}

async function convertSelectedTarget() {
  resetConversionFeedback();
  lastOutputPath.value = "";

  if (!props.tdataPath) {
    conversionState.value = "error";
    resultMessage.value = "select a tdata folder first";
    return;
  }

  const savePath = await save({
    title: selectedOption.value.dialogTitle,
    defaultPath: selectedOption.value.defaultPath,
    filters: [
      {
        name: selectedOption.value.saveFilterName,
        extensions: [selectedOption.value.saveExtension.slice(1)],
      },
    ],
  });

  if (typeof savePath !== "string") {
    return;
  }

  const normalizedOutputPath = normalizeSavePath(
    savePath,
    selectedOption.value.saveExtension,
  );

  isConverting.value = true;
  conversionState.value = "running";
  resultMessage.value = `Preparing ${selectedOption.value.label}.`;
  lastOutputPath.value = normalizedOutputPath;

  try {
    await invoke(selectedOption.value.invokeCommand, {
      tdataPath: props.tdataPath,
      outputPath: normalizedOutputPath,
    });

    conversionState.value = "success";
    resultMessage.value = `${selectedOption.value.successLabel}: ${normalizedOutputPath}`;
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

function normalizeSavePath(
  path: string,
  extension: ".json" | ".session" | ".txt",
) {
  return path.toLowerCase().endsWith(extension) ? path : `${path}${extension}`;
}
</script>

<template>
  <main>
    <section class="field-row" style="justify-content: space-between; align-items: flex-start">
      <div>
        <p style="margin: 0 0 8px"><strong>Conversion from TDATA</strong></p>
        <p>
          Select a <code>tdata</code> folder, then choose the output format and
          save the output file using the system dialog.
        </p>
      </div>

      <button type="button" :disabled="isConverting" @click="$emit('goBack')">Back</button>
    </section>

    <div style="display: flex; gap: 8px; flex-wrap: wrap; align-items: flex-start">
      <form @submit.prevent="convertSelectedTarget" style="flex: 1 1 560px">
        <fieldset>
          <legend>Source</legend>

          <div class="field-row-stacked" style="width: 100%">
            <label for="tdata-path">TDATA Folder</label>
            <input
              id="tdata-path"
              type="text"
              :value="props.tdataPath"
              readonly
              style="width: 100%"
              placeholder="No folder selected yet"
            />
          </div>

          <section class="field-row" style="justify-content: flex-start; margin-top: 8px">
            <button type="button" @click="pickTdataFolder">Select Folder</button>
          </section>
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
              :id="`tdata-target-${option.value}`"
              type="radio"
              name="conversion-target"
              :checked="option.value === props.selectedTarget"
              @change="selectTarget(option.value)"
            />
            <label :for="`tdata-target-${option.value}`">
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
                  <td><code>tdata</code></td>
                </tr>
                <tr>
                  <td>Format</td>
                  <td>{{ selectedOption.label }}</td>
                </tr>
                <tr>
                  <td>Extension</td>
                  <td>{{ selectedOption.saveExtension }}</td>
                </tr>
                <tr v-if="props.tdataPath">
                  <td>Folder</td>
                  <td><code>{{ props.tdataPath }}</code></td>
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
