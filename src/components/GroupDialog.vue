<script setup lang="ts">
import { ref } from "vue";
import { ask } from "@tauri-apps/plugin-dialog";
import Modal from "./Modal.vue";
import MediaField from "./MediaField.vue";
import { errorMessage } from "../api";
import { useLibrary } from "../stores/library";
import type { Group, MediaInput } from "../types";

const props = defineProps<{ group: Group | null }>();
const emit = defineEmits<{ close: [] }>();
const library = useLibrary();

const name = ref(props.group?.name ?? "");
const command = ref(props.group?.commandTemplate ?? "");
const image = ref<MediaInput>({ action: "keep" });
const error = ref<string | null>(null);
const busy = ref(false);

async function save() {
  busy.value = true;
  try {
    await library.saveGroup(props.group?.id ?? null, name.value, command.value, image.value);
    emit("close");
  } catch (e) {
    error.value = errorMessage(e);
  } finally {
    busy.value = false;
  }
}

async function remove() {
  if (!props.group) return;
  const ok = await ask(
    `Delete "${props.group.name}" and all of its games? ROM files on disk are not touched.`,
    { title: "Delete group", kind: "warning", okLabel: "Delete", cancelLabel: "Cancel" },
  );
  if (!ok) return;
  await library.deleteGroup(props.group.id);
  emit("close");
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
.with-image {
  display: grid;
  grid-template-columns: 1fr 150px;
  gap: 16px;
  margin-bottom: 14px;
}
</style>
