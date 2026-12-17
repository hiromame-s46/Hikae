<script lang="ts">
  let { size = 30 }: { size?: number } = $props();
</script>

<span class="brand" style:width="{size}px" style:height="{size}px" aria-hidden="true">
  <svg width="100%" height="100%" viewBox="0 0 40 40" fill="none">
    <path d="M11 8a1.6 1.6 0 0 1 1.6-1.6h14.8A1.6 1.6 0 0 1 29 8v14a2 2 0 0 0 0 4v6c0 .9-.7 1.6-1.6 1.6H12.6c-.9 0-1.6-.7-1.6-1.6v-6a2 2 0 1 0 0-4Z" fill="#fff"/>
    <path d="M14 12h12m-12 4h8" stroke="#a9acd0" stroke-width="1.65" stroke-linecap="round"/>
    <path d="M14 24h12" stroke="#9799b9" stroke-width="1.2" stroke-dasharray="2 1.5"/>
    <circle cx="24.5" cy="29" r="2.2" fill="#ed5f4e"/>
  </svg>
</span>

<style>
  .brand {
    display: inline-grid;
    flex: none;
    place-items: center;
    background: linear-gradient(145deg, #6962ed 0%, #433bc7 68%, #3833a8);
    border-radius: 24%;
    box-shadow: 0 4px 10px -4px #3932be69, inset 0 1px 1px #ffffff4f, 0 0 0 .5px #241fa737;
  }
</style>
