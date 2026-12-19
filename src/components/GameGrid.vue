<script setup lang="ts">
import { mediaUrl } from "../api";
import { useLibrary } from "../stores/library";
import type { Game } from "../types";

const emit = defineEmits<{ add: []; edit: [game: Game] }>();
const library = useLibrary();
</script>

<template>
  <section class="main">
    <header v-if="library.selectedGroup" class="toolbar">
      <h2>{{ library.selectedGroup.name }}</h2>
      <span class="count">{{ library.games.length }} games</span>
      <span class="spacer" />
      <button class="primary" @click="emit('add')">+ Add game</button>
    </header>

    <p v-if="!library.groups.length" class="empty">
      Add a group for a console to get started.
    </p>
    <p v-else-if="!library.games.length" class="empty">
      No games in this group yet.
    </p>

    <div v-else class="grid">
      <div
        v-for="g in library.games"
        :key="g.id"
        class="card"
        :class="{ selected: g.id === library.selectedGameId, running: g.id === library.runningGameId }"
        tabindex="0"
        @click="library.selectedGameId = g.id"
        @dblclick="library.launch(g.id)"
        @keydown.enter="library.launch(g.id)"
      >
        <div class="cover" :class="{ art: g.boxartPath }">
          <img v-if="g.boxartPath" :src="mediaUrl(g.boxartPath)!" alt="" loading="lazy" />
          <span v-else>{{ g.name }}</span>
          <div class="hover-actions">
            <button class="primary" title="Play" @click.stop="library.launch(g.id)">▶ Play</button>
            <button v-if="g.manualPdfPath" title="Open manual" @click.stop="library.openManual(g.id)">Manual</button>
            <button title="Edit" @click.stop="emit('edit', g)">Edit</button>
          </div>
        </div>
        <div class="name" :title="g.name">{{ g.name }}</div>
        <div class="meta">
          {{ g.playCount ? `Played ${g.playCount}×` : "Never played" }}
        </div>
      </div>
    </div>
  </section>
</template>

<style scoped>
.main {
  overflow-y: auto;
  padding: 16px 24px 32px;
}
.toolbar {
  display: flex;
  align-items: baseline;
  gap: 12px;
  margin-bottom: 18px;
}
.toolbar h2 {
  margin: 0;
  font-size: 1.3rem;
}
.count {
  color: var(--muted);
}
.empty {
  color: var(--muted);
  margin-top: 40px;
  text-align: center;
}
.grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(160px, 1fr));
  gap: 22px 18px;
}
.card {
  outline: none;
  cursor: default;
}
.cover {
  position: relative;
  aspect-ratio: 3 / 4;
  border-radius: 8px;
  background: linear-gradient(160deg, #2b3445, #1a2029);
  border: 2px solid transparent;
  display: grid;
  place-items: center;
  padding: 12px;
  text-align: center;
  font-weight: 600;
  color: var(--muted);
  overflow: hidden;
  transition: border-color 0.15s, transform 0.15s;
}
.cover.art {
  padding: 0;
  background: #0d1015;
}
.cover img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}
.card:hover .cover {
  transform: translateY(-2px);
}
.card.selected .cover,
.card:focus-visible .cover {
  border-color: var(--accent);
}
.card.running .cover {
  border-color: var(--ok);
}
.hover-actions {
  position: absolute;
  inset: auto 0 0 0;
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  justify-content: center;
  padding: 10px;
  background: linear-gradient(transparent, rgb(0 0 0 / 0.7));
  opacity: 0;
  transition: opacity 0.15s;
}
.hover-actions button {
  padding: 4px 10px;
  font-size: 0.85rem;
}
.card:hover .hover-actions {
  opacity: 1;
}
.name {
  margin-top: 8px;
  font-weight: 600;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.meta {
  font-size: 0.8rem;
  color: var(--muted);
}
</style>
