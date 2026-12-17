<script lang="ts">
  let { checked, onchange, label }: { checked: boolean; onchange: (v: boolean) => void; label: string } = $props();
</script>

<button class="toggle" role="switch" aria-checked={checked} aria-label={label} onclick={() => onchange(!checked)}>
  <span></span>
</button>

<style>
  .toggle {
    position: relative;
    flex: none;
    width: 36px;
    height: 22px;
    padding: 0;
    border: 0;
    border-radius: 11px;
    background: var(--faint);
    opacity: 0.9;
    transition: background 140ms;
    cursor: pointer;
  }
  .toggle[aria-checked="true"] {
    background: var(--action);
    opacity: 1;
  }
  span {
    position: absolute;
    top: 3px;
    left: 3px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.25);
    transition: transform 160ms cubic-bezier(0.3, 1.3, 0.5, 1);
  }
  .toggle[aria-checked="true"] span {
    transform: translateX(14px);
  }
</style>
