<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'

async function showHelloWorld() {
  await invoke<void>('hello_world')
}
</script>

<template>
  <main class="container">
    <h1>Tauri + Vue + TypeScript + Rust</h1>
    <button type="button" @click="showHelloWorld">HelloWorld</button>
  </main>
</template>

<style scoped>
.container {
  display: flex;
  min-height: 100vh;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 24px;
}

h1 {
  margin: 0;
  font-size: 24px;
  font-weight: 600;
}

button {
  padding: 12px 28px;
  border: 0;
  border-radius: 8px;
  background: #42b883;
  color: #fff;
  font-size: 16px;
  font-weight: 600;
  cursor: pointer;
  transition: background 0.2s ease, transform 0.2s ease;
}

button:hover {
  background: #369870;
  transform: translateY(-1px);
}

button:active {
  transform: translateY(0);
}
</style>
