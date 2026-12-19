<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { mediaUrl } from "../api";
import { useLibrary } from "../stores/library";
import type { Game } from "../types";

const props = defineProps<{ game: Game }>();
const library = useLibrary();

const broken = ref(false);
watch(() => props.game.boxartPath, () => (broken.value = false));

const art = computed(() => (broken.value ? null : mediaUrl(props.game.boxartPath)));
const group = computed(() => library.groupById.get(props.game.groupId) ?? null);
const groupArt = computed(() => mediaUrl(group.value?.imagePath ?? null));
</script>

<template>
  <div class="cover" :class="{ placeholder: !art, landscape: group?.boxartOrientation === 'landscape' }">
    <img v-if="art" class="art" :src="art" alt="" loading="lazy" @error="broken = true" />
    <template v-else>
      <img v-if="groupArt" class="blur" :src="groupArt" alt="" />
      <div class="title">
        <span class="name">{{ game.name }}</span>
        <span v-if="group" class="console">{{ group.name }}</span>
      </div>
    </template>
    <slot />
  </div>
</template>

<style scoped>
.cover {
  position: relative;
  aspect-ratio: 3 / 4;
  border-radius: 8px;
  overflow: hidden;
  background: #0d1015;
  container-type: inline-size;
}
.cover.landscape {
  aspect-ratio: 4 / 3;
}
.landscape .name {
  font-size: clamp(0.85rem, 8cqi, 1.8rem);
}
.art {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}
.placeholder {
  background: linear-gradient(160deg, #2e3a4f, #161b23 70%);
}
.blur {
  position: absolute;
  inset: -12%;
  width: 124%;
  height: 124%;
  object-fit: cover;
  filter: blur(14px) brightness(0.55) saturate(1.2);
}
.title {
  position: absolute;
  inset: 0;
  display: flex;
  flex-direction: column;
  justify-content: center;
  align-items: center;
  gap: 6px;
  padding: 10%;
  text-align: center;
  text-shadow: 0 2px 8px rgb(0 0 0 / 0.6);
}
.name {
  font-weight: 700;
  font-size: clamp(0.85rem, 11cqi, 1.8rem);
  line-height: 1.15;
  overflow-wrap: anywhere;
}
.console {
  font-size: clamp(0.65rem, 6.5cqi, 0.95rem);
  text-transform: uppercase;
  letter-spacing: 0.12em;
  color: var(--accent);
}
</style>
