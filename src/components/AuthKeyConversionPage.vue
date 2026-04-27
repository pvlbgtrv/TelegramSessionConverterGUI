<script setup lang="ts">
import { computed, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import {
  conversionTargetOptions,
  type ConversionTarget as BaseConversionTarget,
} from "../conversionTargets";

type ConversionTarget = BaseConversionTarget | "tdata-folder";
type ConversionState = "idle" | "running" | "success" | "error";
type FileTargetOption = (typeof conversionTargetOptions)[number] & {
  value: Exclude<BaseConversionTarget, "json-file">;
  saveExtension: ".session" | ".txt";
};

type AuthKeyTargetOption = {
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
  dcId: string;
  authKeyHex: string;
  userId: string;
}>();

const emit = defineEmits<{
  goBack: [];
  "update:selectedTarget": [value: ConversionTarget];
  "update:dcId": [value: string];
  "update:authKeyHex": [value: string];
  "update:userId": [value: string];
}>();

function isAuthKeyFileTargetOption(
  option: (typeof conversionTargetOptions)[number],
): option is FileTargetOption {
  return option.value !== "json-file";
}

const targetOptions = computed<AuthKeyTargetOption[]>(() => [
  ...conversionTargetOptions
    .filter(isAuthKeyFileTargetOption)
    .map((option) => ({
      value: option.value,
      label: option.label,
      extensionLabel: option.extensionLabel,
      description: option.description,
      dialogTitle: option.dialogTitle,
      defaultPath: option.defaultPath,
      saveExtension: option.saveExtension,
      saveFilterName: option.saveFilterName,
      invokeCommand: `convert_auth_key_to_${option.invokeCommand}`,
      successLabel: option.successLabel,
      outputKind: "file" as const,
    })),
  {
    value: "tdata-folder",
    label: "TDATA",
    extensionLabel: "folder",
    description: "tdata folder for Telegram Desktop.",
    dialogTitle: "Select a folder for TDATA",
    defaultPath: "tdata",
    saveExtension: "",
    saveFilterName: "",
    invokeCommand: "convert_auth_key_to_tdata_folder",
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

const requiresUserId = computed(
  () =>
    props.selectedTarget === "pyrogram-session" ||
    props.selectedTarget === "pyrogram-string-session" ||
    props.selectedTarget === "tdata-folder",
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

function normalizeAuthKeyHex(value: string) {
  const trimmedValue = value.trim();
  const withoutPrefix = trimmedValue.replace(/^0x/i, "");
  return withoutPrefix.replace(/\s+/g, "");
}

async function convertSelectedTarget() {
  resetConversionFeedback();
  lastOutputPath.value = "";

  const normalizedAuthKeyHex = normalizeAuthKeyHex(props.authKeyHex);
  const parsedDcId = Number.parseInt(props.dcId.trim(), 10);
  const normalizedUserId = props.userId.trim();

  if (!Number.isInteger(parsedDcId)) {
    conversionState.value = "error";
    resultMessage.value = "enter a valid dc_id";
    return;
  }

  if (!normalizedAuthKeyHex) {
    conversionState.value = "error";
    resultMessage.value = "enter the auth key in hex";
    return;
  }

  if (requiresUserId.value && !normalizedUserId) {
    conversionState.value = "error";
    resultMessage.value = "user_id required for pyrogram and tdata";
    return;
  }

  if (normalizedUserId && !/^\d+$/.test(normalizedUserId)) {
    conversionState.value = "error";
    resultMessage.value = "user_id must be positive";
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
      dcId: parsedDcId,
      authKeyHex: normalizedAuthKeyHex,
      userId: normalizedUserId ? Number.parseInt(normalizedUserId, 10) : null,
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

function normalizeSavePath(
  path: string,
  extension: ".session" | ".txt",
) {
  return path.toLowerCase().endsWith(extension) ? path : `${path}${extension}`;
}
</script>

<template>
  <main>
    <section class="field-row" style="justify-content: space-between; align-items: flex-start">
      <div>
        <p style="margin: 0 0 8px"><strong>Conversion from Auth Key</strong></p>
        <p>
          Enter the parameters manually: <code>dc_id</code>, <code>auth_key</code>
          and <code>user_id</code>. It is required for Pyrogram and TDATA.
          After that, choose the output format and save the file.
        </p>
      </div>

      <button type="button" :disabled="isConverting" @click="$emit('goBack')">Back</button>
    </section>

    <div style="display: flex; gap: 8px; flex-wrap: wrap; align-items: flex-start">
      <form @submit.prevent="convertSelectedTarget" style="flex: 1 1 560px">
        <fieldset>
          <legend>Source</legend>

          <div class="field-row-stacked" style="width: 100%">
            <label for="auth-key-dc-id">DC ID</label>
            <input
              id="auth-key-dc-id"
              type="text"
              :value="props.dcId"
              inputmode="numeric"
              style="width: 100%"
              placeholder="For example, 2"
              @input="emit('update:dcId', ($event.target as HTMLInputElement).value)"
            />
          </div>

          <div class="field-row-stacked" style="width: 100%; margin-top: 8px">
            <label for="auth-key-user-id">
              User ID
              {{
                requiresUserId
                  ? "(required for Pyrogram and TDATA)"
                  : "(optional)"
              }}
            </label>
            <input
              id="auth-key-user-id"
              type="text"
              :value="props.userId"
              inputmode="numeric"
              style="width: 100%"
              :placeholder="
                requiresUserId
                  ? 'Required for Pyrogram and TDATA'
                  : 'Needed only if you want to preserve user_id'
              "
              @input="emit('update:userId', ($event.target as HTMLInputElement).value)"
            />
          </div>

          <div class="field-row-stacked" style="width: 100%; margin-top: 8px">
            <label for="auth-key-hex">Auth Key (hex)</label>
            <textarea
              id="auth-key-hex"
              rows="8"
              :value="props.authKeyHex"
              style="width: 100%"
              placeholder="512 hex characters or 256 bytes"
              @input="
                emit(
                  'update:authKeyHex',
                  ($event.target as HTMLTextAreaElement).value,
                )
              "
            />
          </div>

          <div class="field-border" style="padding: 8px; margin-top: 8px">
            Spaces are allowed and will be removed automatically.
            For Pyrogram and TDATA formats, the <code>user_id</code> field is required.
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
              :id="`auth-key-target-${option.value}`"
              type="radio"
              name="conversion-target"
              :checked="option.value === props.selectedTarget"
              @change="selectTarget(option.value)"
            />
            <label :for="`auth-key-target-${option.value}`">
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
                  <td><code>Auth Key</code></td>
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
                <tr v-if="props.dcId.trim()">
                  <td>DC ID</td>
                  <td><code>{{ props.dcId.trim() }}</code></td>
                </tr>
                <tr v-if="props.userId.trim()">
                  <td>User ID</td>
                  <td><code>{{ props.userId.trim() }}</code></td>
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
