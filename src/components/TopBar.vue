<script setup lang="ts">
import { ref } from "vue";
import { useLibrary } from "../stores/library";

const library = useLibrary();
const input = ref<HTMLInputElement>();

defineExpose({
  focusSearch() {
    input.value?.focus();
    input.value?.select();
  },
});
</script>

<template>
  <header class="topbar">
    <div class="search">
      <input
        ref="input"
        v-model="library.searchQuery"
        type="search"
        placeholder="Search all games…  (Ctrl+F)"
        spellcheck="false"
      />
      <button
        v-if="library.searchQuery"
        class="clear"
        title="Clear search"
        @click="library.searchQuery = ''"
      >×</button>
    </div>
    <span class="spacer" />
    <label class="inline">
      Sort
      <select v-model="library.sortKey">
        <option value="name">Name</option>
        <option value="lastPlayed">Last played</option>
        <option value="playCount">Most played</option>
      </select>
    </label>
    <label class="inline" title="Card size">
      Size
      <input v-model.number="library.cardSize" type="range" min="120" max="280" step="10" />
    </label>
  </header>
</template>

<style scoped>
.topbar {
  display: flex;
  align-items: center;
  gap: 18px;
  padding: 10px 24px;
  border-bottom: 1px solid var(--border);
  background: var(--panel);
}
.search {
  position: relative;
  width: min(420px, 45%);
}
.search input {
  padding-right: 30px;
}
.search input::-webkit-search-cancel-button {
  display: none;
}
.clear {
  position: absolute;
  right: 4px;
  top: 50%;
  transform: translateY(-50%);
  border: none;
  background: transparent;
  padding: 0 8px;
  font-size: 1.1rem;
  color: var(--muted);
}
label.inline {
  flex-direction: row;
  align-items: center;
  gap: 8px;
  margin: 0;
}
label.inline select {
  width: auto;
}
input[type="range"] {
  width: 110px;
  padding: 0;
  border: none;
  background: transparent;
  accent-color: var(--accent);
}
input[type="range"]:focus {
  outline: none;
}
</style>
