<script lang="ts" module>
  // 16px の線アイコン。必要最小限のセット。
  export type IconName = "text" | "code" | "url" | "search" | "gear" | "image" | "color" | "pin" | "more" | "hikae" | "check"
    | "stack" | "close" | "up" | "down" | "reverse" | "enter" | "play" | "pause" | "replay"
    | "keyboard" | "history" | "lock" | "pointer" | "arrow" | "book" | "command" | "shield" | "folder" | "eye";
</script>

<script lang="ts">
  let { name, size = 16 }: { name: IconName; size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  {#if name === "text"}
    <path d="M3.5 4.5h9M3.5 8h9M3.5 11.5h5.5" />
  {:else if name === "code"}
    <path d="M6 4.5 2.8 8 6 11.5M10 4.5 13.2 8 10 11.5" />
  {:else if name === "url"}
    <path d="M6.8 9.2a2.6 2.6 0 0 0 3.7 0l2.1-2.1a2.6 2.6 0 0 0-3.7-3.7l-.9.9" />
    <path d="M9.2 6.8a2.6 2.6 0 0 0-3.7 0L3.4 8.9a2.6 2.6 0 0 0 3.7 3.7l.9-.9" />
  {:else if name === "image"}
    <rect x="2.5" y="3" width="11" height="10" rx="1.5" />
    <path d="m3 11.5 3.2-3.2 2.3 2.3 1.6-1.6 3 3" />
  {:else if name === "color"}
    <circle cx="8" cy="8" r="5.2" />
    <path d="M8 2.8v10.4" />
  {:else if name === "search"}
    <circle cx="7" cy="7" r="4.2" />
    <path d="m10.2 10.2 3.3 3.3" />
  {:else if name === "gear"}
    <circle cx="8" cy="8" r="2" />
    <path d="M8 1.8v1.6M8 12.6v1.6M14.2 8h-1.6M3.4 8H1.8M12.4 3.6l-1.1 1.1M4.7 11.3l-1.1 1.1M12.4 12.4l-1.1-1.1M4.7 4.7 3.6 3.6" />
  {:else if name === "pin"}
    <path d="M6 2.5h4M6.8 2.5v3.6L4.6 8.6h6.8L9.2 6.1V2.5M8 8.6v4.9" />
  {:else if name === "more"}
    <circle cx="3.6" cy="8" r=".6" fill="currentColor" />
    <circle cx="8" cy="8" r=".6" fill="currentColor" />
    <circle cx="12.4" cy="8" r=".6" fill="currentColor" />
  {:else if name === "check"}
    <path d="m3.5 8.4 2.9 2.9 6-6.6" stroke-width="1.8" />
  {:else if name === "stack"}
    <rect x="1.8" y="1.9" width="12.4" height="4.2" rx="1.4" />
    <path d="M2.4 9.7h11.2M2.4 13.4h7.3" />
  {:else if name === "close"}
    <path d="m4 4 8 8M4 12l8-8" />
  {:else if name === "up"}
    <path d="m3.5 10 4.5-4.5 4.5 4.5" />
  {:else if name === "down"}
    <path d="m3.5 6 4.5 4.5L12.5 6" />
  {:else if name === "reverse"}
    <path d="M5 13V2.5L2 5.5m3-3 3 3M11 3v10.5l3-3m-3 3-3-3" />
  {:else if name === "enter"}
    <path d="M13.5 3v4.8a2 2 0 0 1-2 2h-9m3.6-3.5-3.6 3.5 3.6 3.6" />
  {:else if name === "play"}
    <path fill="currentColor" stroke="none" d="M4 3.2Q4 1.5 5.5 2.4l8 4.7q1.5.9 0 1.8l-8 4.7Q4 14.5 4 12.8Z" />
  {:else if name === "pause"}
    <path d="M5.4 3.6v8.8m5.2 0V3.6" stroke-width="2.8" />
  {:else if name === "replay"}
    <path d="M3 6a5.4 5.4 0 1 1-.2 3.6M3 2v4h4" />
  {:else if name === "keyboard"}
    <rect x="1.3" y="3.1" width="13.4" height="9.8" rx="2" />
    <path d="M4 6h.2M6.6 6h.2M9.2 6h.2M11.8 6h.2M4 8.1h.2M6.6 8.1h.2M9.2 8.1h.2M11.8 8.1h.2M5.6 10.3h4.8" />
  {:else if name === "history"}
    <path d="M2.4 6a5.9 5.9 0 1 1-.1 3.7M2 2.5V6h3.6M8 4.7V8l2.4 1.6" />
  {:else if name === "lock"}
    <rect x="3" y="7" width="10" height="7" rx="2" />
    <path d="M5 7V5a3 3 0 0 1 6 0v2m-3 3v1.4" />
  {:else if name === "pointer"}
    <path d="m2.2 1.8 11.7 5-5 1.7L7 13.8Z" />
  {:else if name === "arrow"}
    <path d="M2.5 8h11m-4.6-4.6L13.5 8l-4.6 4.6" />
  {:else if name === "book"}
    <path d="M8 4Q5 2.1 1.5 3v9q3.5-1 6.5 1 3-2 6.5-1V3Q11 2.1 8 4v9" />
  {:else if name === "command"}
    <path d="M5.7 5.7H4a2 2 0 1 1 1.7-2v8.5a2 2 0 1 1-2-2h8.6a2 2 0 1 1-2 2V3.7a2 2 0 1 1 2 2Z" />
  {:else if name === "shield"}
    <path d="M8 1.5l5.5 2v4q0 4.7-5.5 7-5.5-2.3-5.5-7v-4ZM5.5 8l1.7 1.7 3.4-3.5" />
  {:else if name === "folder"}
    <path d="M1.5 5.5v-1A1.5 1.5 0 0 1 3 3h3l1.5 1.5H13A1.5 1.5 0 0 1 14.5 6v5.5A1.5 1.5 0 0 1 13 13H3a1.5 1.5 0 0 1-1.5-1.5Zm0 1.5h13" />
  {:else if name === "eye"}
    <path d="M1.4 8q6.6-9 13.2 0-6.6 9-13.2 0Z" /><circle cx="8" cy="8" r="2" />
  {:else if name === "hikae"}
    <!-- 半券: 両脇の切り欠きと切り取り線 -->
    <path d="M2.5 4h11v2.4a1.6 1.6 0 0 0 0 3.2V12h-11V9.6a1.6 1.6 0 0 0 0-3.2Z" />
    <path d="M10.5 4.8v.8M10.5 7.6v.8M10.5 10.4v.8" />
  {/if}
</svg>
