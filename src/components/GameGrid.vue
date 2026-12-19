<script setup lang="ts">
import { computed, nextTick, ref, watch } from "vue";
import Cover from "./Cover.vue";
import { useLibrary } from "../stores/library";
import type { Game } from "../types";

const emit = defineEmits<{ add: []; edit: [game: Game] }>();
const library = useLibrary();
const grid = ref<HTMLElement>();

/** Landscape covers get wider cards so they keep a similar size. */
const cardWidth = computed(() =>
  !library.searching && library.selectedGroup?.boxartOrientation === "landscape"
    ? Math.round(library.cardSize * 1.4)
    : library.cardSize,
);

defineExpose({
  /** Number of cards per row, for arrow-key movement. */
  columns(): number {
    if (!grid.value) return 1;
    return getComputedStyle(grid.value).gridTemplateColumns.split(" ").length || 1;
  },
});

// Keep the selected card in view (arrow keys, search).
watch(
  () => library.selectedGameId,
  async (id) => {
    await nextTick();
    grid.value
      ?.querySelector(`[data-game-id="${id}"]`)
      ?.scrollIntoView({ block: "nearest", behavior: "smooth" });
  },
);
</script>

<template>
  <section class="main">
    <header v-if="library.searching" class="toolbar">
      <h2>Search</h2>
      <span class="count">{{ library.visibleGames.length }} found for “{{ library.searchQuery.trim() }}”</span>
    </header>
    <header v-else-if="library.selectedGroup" class="toolbar">
      <h2>{{ library.selectedGroup.name }}</h2>
      <span class="count">{{ library.visibleGames.length }} games</span>
      <span class="spacer" />
      <button class="primary" @click="emit('add')">+ Add game</button>
    </header>

    <Transition name="fade" mode="out-in">
      <p v-if="!library.groups.length" key="no-groups" class="empty">
        Add a group for a console to get started.
      </p>
      <p v-else-if="!library.visibleGames.length" key="no-games" class="empty">
        {{ library.searching ? "No games match your search." : "No games in this group yet." }}
      </p>
      <div
        v-else
        ref="grid"
        :key="library.searching ? 'search' : library.selectedGroupId!"
        class="grid"
        :style="{ '--card': cardWidth + 'px' }"
      >
        <div
          v-for="g in library.visibleGames"
          :key="g.id"
          :data-game-id="g.id"
          class="card"
          :class="{ selected: g.id === library.selectedGameId, running: g.id === library.runningGameId }"
          @click="library.selectedGameId = g.id"
          @dblclick="library.launch(g.id)"
        >
          <Cover :game="g">
            <div class="hover-actions">
              <button class="primary" title="Play" @click.stop="library.launch(g.id)">▶ Play</button>
              <button title="Edit" @click.stop="emit('edit', g)">Edit</button>
            </div>
          </Cover>
          <div class="name" :title="g.name">{{ g.name }}</div>
          <div class="meta">
            <template v-if="library.searching">{{ library.groupById.get(g.groupId)?.name }} · </template>
            {{ g.playCount ? `Played ${g.playCount}×` : "Never played" }}
          </div>
        </div>
      </div>
    </Transition>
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
  grid-template-columns: repeat(auto-fill, minmax(var(--card), 1fr));
  gap: 22px 18px;
}
.card {
  cursor: default;
}
.card :deep(.cover) {
  border: 2px solid transparent;
  transition: border-color 0.15s, transform 0.18s ease, box-shadow 0.18s ease;
}
.card:hover :deep(.cover) {
  transform: translateY(-3px);
  box-shadow: 0 10px 24px rgb(0 0 0 / 0.45);
}
.card.selected :deep(.cover) {
  border-color: var(--accent);
}
.card.running :deep(.cover) {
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
  background: linear-gradient(transparent, rgb(0 0 0 / 0.75));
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
