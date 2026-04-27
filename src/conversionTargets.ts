export type ConversionTarget =
  | "json-file"
  | "telethon-session"
  | "telethon-string-session"
  | "pyrogram-session"
  | "pyrogram-string-session";

export type TargetOption = {
  value: ConversionTarget;
  label: string;
  extensionLabel: string;
  description: string;
  dialogTitle: string;
  defaultPath: string;
  saveExtension: ".json" | ".session" | ".txt";
  saveFilterName: string;
  invokeCommand: "json" | "telethon_session" | "telethon_string_session" | "pyrogram_session" | "pyrogram_string_session";
  successLabel: string;
};

export const conversionTargetOptions: TargetOption[] = [
  {
    value: "json-file",
    label: "JSON",
    extensionLabel: ".json",
    description: "Array of accounts extracted from tdata, including auth keys.",
    dialogTitle: "Save JSON",
    defaultPath: "session-export.json",
    saveExtension: ".json",
    saveFilterName: "JSON",
    invokeCommand: "json",
    successLabel: "JSON saved",
  },
  {
    value: "telethon-session",
    label: "Telethon session",
    extensionLabel: ".session",
    description: "SQLite session file for Telethon.",
    dialogTitle: "Save Telethon session",
    defaultPath: "telethon.session",
    saveExtension: ".session",
    saveFilterName: "Telethon Session",
    invokeCommand: "telethon_session",
    successLabel: "Telethon session saved",
  },
  {
    value: "telethon-string-session",
    label: "Telethon StringSession",
    extensionLabel: ".txt",
    description: "String session for quick use in Telethon code.",
    dialogTitle: "Save Telethon StringSession",
    defaultPath: "telethon-string-session.txt",
    saveExtension: ".txt",
    saveFilterName: "Text",
    invokeCommand: "telethon_string_session",
    successLabel: "Telethon StringSession saved",
  },
  {
    value: "pyrogram-session",
    label: "Pyrogram session",
    extensionLabel: ".session",
    description: "SQLite session file for Pyrogram.",
    dialogTitle: "Save Pyrogram session",
    defaultPath: "pyrogram.session",
    saveExtension: ".session",
    saveFilterName: "Pyrogram Session",
    invokeCommand: "pyrogram_session",
    successLabel: "Pyrogram session saved",
  },
  {
    value: "pyrogram-string-session",
    label: "Pyrogram session_string",
    extensionLabel: ".txt",
    description: "String session for embedding into Pyrogram code.",
    dialogTitle: "Save Pyrogram session_string",
    defaultPath: "pyrogram-session-string.txt",
    saveExtension: ".txt",
    saveFilterName: "Text",
    invokeCommand: "pyrogram_string_session",
    successLabel: "Pyrogram session_string saved",
  },
];
