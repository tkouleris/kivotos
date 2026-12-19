<script setup lang="ts">
import { ref } from "vue";
import Modal from "./Modal.vue";
import { confirmDeleteGroup } from "../confirm";
import MediaField from "./MediaField.vue";
import { errorMessage } from "../api";
import { useLibrary } from "../stores/library";
import type { Group, MediaInput, Orientation } from "../types";

const props = defineProps<{ group: Group | null }>();
const emit = defineEmits<{ close: [] }>();
const library = useLibrary();

const name = ref(props.group?.name ?? "");
const command = ref(props.group?.commandTemplate ?? "");
const image = ref<MediaInput>({ action: "keep" });
const orientation = ref<Orientation>(props.group?.boxartOrientation ?? "portrait");
const error = ref<string | null>(null);
const busy = ref(false);

async function save() {
  busy.value = true;
  try {
    await library.saveGroup(
      props.group?.id ?? null, name.value, command.value, orientation.value, image.value,
    );
    emit("close");
  } catch (e) {
    error.value = errorMessage(e);
  } finally {
    busy.value = false;
  }
}

async function remove() {
  if (props.group && (await confirmDeleteGroup(props.group))) emit("close");
}
</script>

<template>
  <Modal :title="group ? 'Edit group' : 'Add group'" @close="emit('close')">
    <form @submit.prevent="save">
      <div class="with-image">
        <div class="fields">
          <label>
            Name
            <input v-model="name" placeholder="Super Nintendo" autofocus />
          </label>
          <div class="field">
            <span>Boxart</span>
            <div class="segmented" role="radiogroup" aria-label="Boxart shape">
              <button
                v-for="o in (['portrait', 'landscape'] as const)"
                :key="o"
                type="button"
                role="radio"
                :aria-checked="orientation === o"
                :class="{ on: orientation === o }"
                @click="orientation = o"
              >
                <span class="shape" :class="o" />
                {{ o === "portrait" ? "Portrait" : "Landscape" }}
              </button>
            </div>
          </div>
        </div>
        <MediaField v-model="image" label="Image" type="image" :current="group?.imagePath ?? null" />
      </div>
      <label>
        Emulator command
        <input v-model="command" class="mono" placeholder="mednafen {rom}" spellcheck="false" />
      </label>
      <p class="hint">
        <code>{rom}</code> is replaced by the game's file. The command runs without a shell,
        so pipes and <code>$VARS</code> don't work; a leading <code>~</code> does.<br />
        Examples: <code>mednafen {rom}</code>, <code>dolphin-emu -b -e {rom}</code>,
        <code>flatpak run org.libretro.RetroArch -L ~/.config/retroarch/cores/snes9x_libretro.so {rom}</code>
      </p>
      <p v-if="error" class="form-error">{{ error }}</p>
      <div class="actions">
        <button v-if="group" type="button" class="danger" @click="remove">Delete</button>
        <span class="spacer" />
        <button type="button" @click="emit('close')">Cancel</button>
        <button type="submit" class="primary" :disabled="busy">Save</button>
      </div>
    </form>
  </Modal>
</template>

<style scoped>
.field {
  display: flex;
  flex-direction: column;
  gap: 5px;
  font-size: 0.9rem;
  color: var(--muted);
}
.segmented {
  display: flex;
  padding: 3px;
  gap: 3px;
  border-radius: 7px;
  border: 1px solid var(--border);
  background: var(--bg);
}
.segmented button {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  border: none;
  background: transparent;
  color: var(--muted);
  padding: 5px 10px;
}
.segmented button.on {
  background: var(--selected);
  color: var(--text);
}
.shape {
  display: inline-block;
  border: 2px solid currentColor;
  border-radius: 2px;
}
.shape.portrait {
  width: 10px;
  height: 14px;
}
.shape.landscape {
  width: 14px;
  height: 10px;
}
.with-image {
  display: grid;
  grid-template-columns: 1fr 150px;
  gap: 16px;
  margin-bottom: 14px;
}
</style>
