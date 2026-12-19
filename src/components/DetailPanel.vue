<script setup lang="ts">
import { computed } from "vue";
import Cover from "./Cover.vue";
import { mediaUrl, timeAgo } from "../api";
import { useLibrary } from "../stores/library";
import type { Game } from "../types";

const emit = defineEmits<{ edit: [game: Game] }>();
const library = useLibrary();

const game = computed(() => library.selectedGame);
const group = computed(() => (game.value ? library.groupById.get(game.value.groupId) : null));
const cart = computed(() => mediaUrl(game.value?.cartImagePath ?? null));
const running = computed(() => game.value != null && library.runningGameId === game.value.id);
</script>

<template>
  <aside class="detail">
    <Transition name="fade" mode="out-in">
      <div v-if="game" :key="game.id" class="content">
        <Cover :game="game" class="big" />
        <img v-if="cart" class="cart" :src="cart" alt="Cart" />
        <h2 :title="game.name">{{ game.name }}</h2>
        <p class="group">{{ group?.name }}</p>
        <dl>
          <dt>Last played</dt>
          <dd :title="game.lastPlayed ? game.lastPlayed + ' UTC' : ''">{{ timeAgo(game.lastPlayed) }}</dd>
          <dt>Times played</dt>
          <dd>{{ game.playCount }}</dd>
        </dl>
        <button
          class="primary play"
          :disabled="library.runningGameId != null"
          @click="library.launch(game.id)"
        >{{ running ? "Playing…" : "▶  Play" }}</button>
        <div class="row">
          <button v-if="game.manualPdfPath" @click="library.openManual(game.id)">Manual</button>
          <button @click="emit('edit', game)">Edit</button>
        </div>
        <p class="rom" :title="game.romPath">{{ game.romPath }}</p>
        <p v-if="library.gamepadCount" class="pad-hint">
          <b>A</b> Play · <b>Y</b> Manual · <b>B</b> Back · <b>LB</b>/<b>RB</b> Group
        </p>
      </div>
      <p v-else class="empty">Select a game to see its details.</p>
    </Transition>
  </aside>
</template>

<style scoped>
.detail {
  border-left: 1px solid var(--border);
  background: var(--panel);
  overflow-y: auto;
  padding: 20px;
}
.content {
  display: flex;
  flex-direction: column;
  gap: 10px;
}
.big {
  box-shadow: 0 12px 30px rgb(0 0 0 / 0.45);
}
.cart {
  align-self: center;
  max-width: 60%;
  max-height: 110px;
  object-fit: contain;
  margin-top: 4px;
}
h2 {
  margin: 6px 0 0;
  font-size: 1.25rem;
  line-height: 1.25;
  overflow-wrap: anywhere;
}
.group {
  margin: -6px 0 0;
  color: var(--accent);
  font-size: 0.8rem;
  text-transform: uppercase;
  letter-spacing: 0.1em;
}
dl {
  display: grid;
  grid-template-columns: auto 1fr;
  gap: 4px 12px;
  margin: 4px 0;
  font-size: 0.9rem;
}
dt {
  color: var(--muted);
}
dd {
  margin: 0;
  text-align: right;
}
.play {
  padding: 12px;
  font-size: 1.1rem;
  letter-spacing: 0.05em;
}
.row {
  display: flex;
  gap: 8px;
}
.row button {
  flex: 1;
}
.rom {
  margin: 4px 0 0;
  font-size: 0.75rem;
  color: var(--muted);
  overflow-wrap: anywhere;
  user-select: text;
}
.pad-hint {
  margin: 6px 0 0;
  font-size: 0.75rem;
  color: var(--muted);
}
.pad-hint b {
  display: inline-block;
  min-width: 1.6em;
  padding: 0 4px;
  border-radius: 4px;
  background: var(--border);
  color: var(--text);
  text-align: center;
  font-size: 0.7rem;
}
.empty {
  color: var(--muted);
  text-align: center;
  margin-top: 40px;
}
</style>
