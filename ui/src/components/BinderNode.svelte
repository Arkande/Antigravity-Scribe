<script lang="ts">
    import type { TreeNode } from "../lib/types";
    import { FileType } from "../lib/types";

    export let node: TreeNode;
    export let level: number = 0;

    let expanded = true;

    function toggle() {
        expanded = !expanded;
    }

    // Icons based on type (simple unicode or text for now)
    function getIcon(type: FileType) {
        switch (type) {
            case FileType.Scene:
                return "📄";
            case FileType.Chapter:
                return "📁";
            case FileType.Part:
                return "📚";
            case FileType.Note:
                return "📝";
            case FileType.Character:
                return "👤";
            case FileType.Place:
                return "🏞️";
            case FileType.Research:
                return "🔍";
            default:
                return "❓";
        }
    }
</script>

<div class="node" style="padding-left: {level * 20}px">
    <div class="header">
        {#if node.mChildren && node.mChildren.length > 0}
            <button on:click={toggle}>
                {expanded ? "▼" : "▶"}
            </button>
        {:else}
            <span class="spacer"></span>
        {/if}
        <span class="icon">{getIcon(node.mType)}</span>
        <span class="title">{node.mTitle}</span>
    </div>

    {#if expanded && node.mChildren && node.mChildren.length > 0}
        <div class="children">
            {#each node.mChildren as child (child.mId)}
                <svelte:self node={child} level={level + 1} />
            {/each}
        </div>
    {/if}
</div>

<style>
    .node {
        font-family: sans-serif;
        user-select: none;
    }
    .header {
        display: flex;
        align-items: center;
        padding: 2px 4px;
        cursor: pointer;
        border-radius: 4px;
    }
    .header:hover {
        background-color: #eee;
    }
    button {
        background: none;
        border: none;
        cursor: pointer;
        font-size: 0.8rem;
        width: 20px;
        padding: 0;
        text-align: center;
    }
    .spacer {
        width: 20px;
        display: inline-block;
    }
    .icon {
        margin-right: 6px;
    }
</style>
