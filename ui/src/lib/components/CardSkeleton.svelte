<!-- A catalog card placeholder with the real card's geometry (design: Skeleton.md, CatalogLoading). It is hidden from
     assistive technology: announce loading once with a status line next to the grid. -->
<script lang="ts">
  interface Props {
    /** Position in the grid; picks one of the design's width patterns so neighbours differ. */
    index?: number;
  }

  const { index = 0 }: Props = $props();

  // Title and author line, in %.
  const patterns = [
    [92, 58],
    [64, 46],
    [80, 62],
    [56, 40],
    [88, 70],
    [70, 50],
    [94, 56],
    [60, 64],
    [86, 42],
    [72, 60],
    [78, 52],
    [66, 44],
  ] as const;

  const widths = $derived(patterns[Math.abs(Math.trunc(index)) % patterns.length] ?? patterns[0]);
</script>

<div class="dl-card skeleton" aria-hidden="true">
  <span class="dl-skel dl-skel--thumb"></span>
  <div class="dl-card__body">
    <span class="dl-skel dl-skel--title" style:width={`${widths[0]}%`}></span>
    <span class="dl-skel dl-skel--text" style:width={`${widths[1]}%`}></span>
    <div class="dl-card__meta"><span class="dl-skel dl-skel--text short"></span></div>
  </div>
</div>

<style>
  .skeleton {
    cursor: default;
  }

  .short {
    width: 40px;
  }
</style>
