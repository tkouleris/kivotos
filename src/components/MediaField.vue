<script setup lang="ts">
import { computed } from "vue";
import { open } from "@tauri-apps/plugin-dialog";
import { mediaUrl } from "../api";
import type { MediaInput } from "../types";

const props = defineProps<{
  label: string;
  type: "image" | "pdf";
  /** The file currently saved, if any. */
  current: string | null;
}>();
const model = defineModel<MediaInput>({ required: true });

const FILTERS = {
  image: { name: "Images", extensions: ["png", "jpg", "jpeg", "webp", "gif"] },
  pdf: { name: "PDF", extensions: ["pdf"] },
};

const fileName = (p: string) => p.split("/").pop() ?? p;

/** What the field will hold after saving. */
const state = computed(() => {
  const m = model.value;
  if (m.action === "set") return { kind: "new" as const, path: m.path };
  if (m.action === "keep" && props.current) return { kind: "saved" as const, path: props.current };
  return { kind: "empty" as const, path: null };
});

const preview = computed(() =>
  props.type === "image" && state.value.kind === "saved" ? mediaUrl(state.value.path) : null,
);

async function browse() {
  const path = await open({
    title: `Choose ${props.label.toLowerCase()}`,
    multiple: false,
    directory: false,
    filters: [FILTERS[props.type]],
  });
  if (typeof path === "string") model.value = { action: "set", path };
}

function remove() {
  model.value = props.current ? { action: "clear" } : { action: "keep" };
}

function undo() {
  model.value = { action: "keep" };
}
</script>

<template>
  <div class="media-field">
    <span class="label">{{ label }}</span>
    <div class="box" :class="[type, state.kind]">
      <img v-if="preview" :src="preview" alt="" />
      <span v-else-if="state.kind === 'new'" class="note">
        {{ fileName(state.path) }}<br /><small>copied on save</small>
      </span>
      <span v-else-if="state.kind === 'saved'" class="note">{{ type === "pdf" ? "PDF manual" : "Image" }}</span>
      <span v-else class="note muted">None</span>
    </div>
    <div class="buttons">
      <button type="button" @click="browse">{{ state.kind === "empty" ? "Choose…" : "Change…" }}</button>
      <button v-if="state.kind !== 'empty'" type="button" class="link" @click="remove">Remove</button>
      <button v-else-if="model.action === 'clear'" type="button" class="link" @click="undo">Undo</button>
    </div>
  </div>
</template>

<style scoped>
.media-field {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-size: 0.9rem;
  color: var(--muted);
}
.box {
  display: grid;
  place-items: center;
  height: 120px;
  border: 1px dashed var(--border);
  border-radius: 6px;
  background: var(--bg);
  overflow: hidden;
  text-align: center;
  padding: 4px;
}
.box.saved,
.box.new {
  border-style: solid;
}
.box img {
  max-width: 100%;
  max-height: 100%;
  object-fit: contain;
}
.note {
  font-size: 0.8rem;
  color: var(--text);
  word-break: break-all;
}
.note.muted {
  color: var(--muted);
}
.buttons {
  display: flex;
  gap: 4px;
}
.buttons button {
  padding: 3px 10px;
  font-size: 0.85rem;
}
button.link {
  background: transparent;
  border-color: transparent;
  color: var(--muted);
}
</style>
