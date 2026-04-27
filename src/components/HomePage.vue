<script setup lang="ts">
defineEmits<{
  openTdataConversion: [];
  openTelethonConversion: [];
  openTelethonStringConversion: [];
  openPyrogramConversion: [];
  openPyrogramStringConversion: [];
  openAuthKeyConversion: [];
}>();
</script>

<template>
  <main>
    <fieldset>
      <legend>Select Conversion Mode</legend>

      <p style="margin-top: 0">Choose a source format</p>

      <div class="field-row" style="margin-top: 8px">
        <button type="button" @click="$emit('openTdataConversion')">From TDATA</button>
        <button type="button" @click="$emit('openTelethonConversion')">
          From Telethon.session
        </button>
        <button type="button" @click="$emit('openPyrogramConversion')">
          From Pyrogram.session
        </button>
        <button type="button" @click="$emit('openAuthKeyConversion')">
          From Auth Key
        </button>
      </div>

      <div class="field-row" style="margin-top: 8px">
        <button type="button" @click="$emit('openTelethonStringConversion')">
          From Telethon StringSession
        </button>
        <button type="button" @click="$emit('openPyrogramStringConversion')">
          From Pyrogram session_string
        </button>
      </div>
    </fieldset>

    <fieldset style="margin-top: 12px">
      <legend>Supported Conversions</legend>

      <div class="sunken-panel" style="padding: 0; overflow: auto">
        <table style="width: 100%">
          <thead>
            <tr>
              <th>To \ From</th>
              <th><code>tdata</code></th>
              <th><code>Telethon session</code></th>
              <th><code>Telethon StringSession</code></th>
              <th><code>Pyrogram session</code></th>
              <th><code>Pyrogram session_string</code></th>
              <th><code>Auth Key</code></th>
            </tr>
          </thead>
          <tbody>
            <tr>
              <td><code>JSON</code></td>
              <td>Yes</td>
              <td>No</td>
              <td>No</td>
              <td>No</td>
              <td>No</td>
              <td>No</td>
            </tr>
            <tr>
              <td><code>Telethon session</code></td>
              <td>Yes</td>
              <td>No</td>
              <td>Yes</td>
              <td>Yes</td>
              <td>Yes</td>
              <td>Yes</td>
            </tr>
            <tr>
              <td><code>Telethon StringSession</code></td>
              <td>Yes</td>
              <td>Yes</td>
              <td>No</td>
              <td>Yes</td>
              <td>Yes</td>
              <td>Yes</td>
            </tr>
            <tr>
              <td><code>Pyrogram session</code></td>
              <td>Yes</td>
              <td>Yes</td>
              <td>Yes</td>
              <td>No</td>
              <td>Yes</td>
              <td>Yes</td>
            </tr>
            <tr>
              <td><code>Pyrogram session_string</code></td>
              <td>Yes</td>
              <td>Yes</td>
              <td>Yes</td>
              <td>Yes</td>
              <td>No</td>
              <td>Yes</td>
            </tr>
            <tr>
              <td><code>TDATA</code></td>
              <td>No</td>
              <td>Yes</td>
              <td>Yes</td>
              <td>Yes</td>
              <td>Yes</td>
              <td>Yes</td>
            </tr>
            <tr>
              <td><code>Auth Key</code></td>
              <td>No</td>
              <td>Yes</td>
              <td>Yes</td>
              <td>Yes</td>
              <td>Yes</td>
              <td>No</td>
            </tr>
          </tbody>
        </table>
      </div>
    </fieldset>
  </main>
</template>
