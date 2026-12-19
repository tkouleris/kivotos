<script setup lang="ts">
import { ref } from "vue";
import { ask, open } from "@tauri-apps/plugin-dialog";
import Modal from "./Modal.vue";
import MediaField from "./MediaField.vue";
import { api, errorMessage } from "../api";
import { useLibrary } from "../stores/library";
import type { Game, GameMedia } from "../types";

const props = defineProps<{ game: Game | null; groupId: number }>();
const emit = defineEmits<{ close: [] }>();
const library = useLibrary();

const name = ref(props.game?.name ?? "");
const romPath = ref(props.game?.romPath ?? "");
const groupId = ref(props.game?.groupId ?? props.groupId);
const media = ref<GameMedia>({
  boxart: { action: "keep" },
  cart: { action: "keep" },
  manual: { action: "keep" },
});
const error = ref<string | null>(null);
const busy = ref(false);

async function pickRom() {
  const path = await open({ title: "Choose a ROM", multiple: false, directory: false });
  if (typeof path !== "string") return;
  romPath.value = path;
  if (!name.value.trim()) name.value = await api.nameFromFilename(path);
}

async function save() {
  busy.value = true;
  try {
    await library.saveGame(props.game?.id ?? null, groupId.value, name.value, romPath.value, media.value);
    emit("close");
  } catch (e) {
    error.value = errorMessage(e);
  } finally {
    busy.value = false;
  }
}

async function remove() {
  if (!props.game) return;
  const ok = await ask(
    `Remove "${props.game.name}" from the library? The ROM file on disk is not touched.`,
    { title: "Remove game", kind: "warning", okLabel: "Remove", cancelLabel: "Cancel" },
  );
  if (!ok) return;
  await library.deleteGame(props.game.id);
  emit("close");
}
</script>

<template>
  <Modal :title="game ? 'Edit game' : 'Add game'" @close="emit('close')">
    <form @submit.prevent="save">
      <label>
        ROM file
        <span class="row">
          <input v-model="romPath" class="mono" placeholder="/path/to/game.sfc" spellcheck="false" />
          <button type="button" @click="pickRom">Browse…</button>
        </span>
      </label>
      <label>
        Name
        <input v-model="name" placeholder="Filled in from the file name" />
      </label>
      <label v-if="game">
        Group
        <select v-model="groupId">
          <option v-for="g in library.groups" :key="g.id" :value="g.id">{{ g.name }}</option>
        </select>
      </label>
      <div class="media">
        <MediaField v-model="media.boxart" label="Boxart" type="image" :current="game?.boxartPath ?? null" />
        <MediaField v-model="media.cart" label="Cart" type="image" :current="game?.cartImagePath ?? null" />
        <MediaField v-model="media.manual" label="Manual" type="pdf" :current="game?.manualPdfPath ?? null" />
      </div>
      <p v-if="error" class="form-error">{{ error }}</p>
      <div class="actions">
        <button v-if="game" type="button" class="danger" @click="remove">Remove</button>
        <span class="spacer" />
        <button type="button" @click="emit('close')">Cancel</button>
        <button type="submit" class="primary" :disabled="busy">Save</button>
      </div>
    </form>
  </Modal>
</template>

<style scoped>
.media {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 14px;
  margin-bottom: 16px;
}
</style>
