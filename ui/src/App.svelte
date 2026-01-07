<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import type { TreeNode } from "./lib/types";
  import BinderNode from "./components/BinderNode.svelte";

  let projectPath = "/home/patrice/Documents/Dev/Rust/Antigravity/Scribe"; // Default for dev convenience
  let projectTree: TreeNode | null = null;
  let errorMsg: string | null = null;

  async function loadProject() {
    try {
      errorMsg = null;
      console.log("Loading project from:", projectPath);
      projectTree = await invoke<TreeNode>("loadProject", {
        path: projectPath,
      });
      console.log("Project loaded:", projectTree);
    } catch (e) {
      console.error("Error loading project:", e);
      errorMsg = String(e);
      projectTree = null;
    }
  }
</script>

<main class="app-container">
  <div class="sidebar">
    <div class="toolbar">
      <input type="text" bind:value={projectPath} placeholder="Project Path" />
      <button on:click={loadProject}>Load</button>
    </div>

    {#if errorMsg}
      <div class="error">{errorMsg}</div>
    {/if}

    {#if projectTree}
      <div class="binder">
        <BinderNode node={projectTree} />
      </div>
    {:else if !errorMsg}
      <div class="empty-state">No project loaded</div>
    {/if}
  </div>

  <div class="editor-area">
    <h1>Scribe</h1>
    <p>Select a file to edit...</p>
  </div>
</main>

<style>
  :global(body) {
    margin: 0;
    padding: 0;
    height: 100vh;
    font-family: "Segoe UI", Tahoma, Geneva, Verdana, sans-serif;
  }
  .app-container {
    display: flex;
    height: 100vh;
    width: 100vw;
    overflow: hidden;
  }
  .sidebar {
    width: 300px;
    background-color: #f5f5f5;
    border-right: 1px solid #ddd;
    display: flex;
    flex-direction: column;
  }
  .toolbar {
    padding: 10px;
    display: flex;
    gap: 5px;
    border-bottom: 1px solid #ddd;
  }
  input {
    flex: 1;
    font-size: 0.8rem;
    padding: 4px;
  }
  .binder {
    flex: 1;
    overflow-y: auto;
    padding: 10px;
  }
  .editor-area {
    flex: 1;
    padding: 20px;
    background-color: white;
  }
  .error {
    color: red;
    padding: 10px;
    font-size: 0.8rem;
  }
  .empty-state {
    padding: 20px;
    color: #888;
    text-align: center;
  }
</style>
