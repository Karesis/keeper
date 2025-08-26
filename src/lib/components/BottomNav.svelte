<!-- src/lib/components/BottomNav.svelte -->
<script lang="ts">
    // 我们暂时只保留一个固定的主页图标，所以不再需要 page store
</script>

<nav
    class="bg-white shadow-top h-16 flex items-center justify-around fixed bottom-0 left-0 right-0 z-10"
>
    <!-- 目前只有一个页面，所以只显示一个高亮的主页图标 -->
    <a href="/" class="text-center text-blue-600">
        <div class="text-2xl">🏠</div>
        <span class="text-xs">主页</span>
    </a>
</nav>

<style>
    .shadow-top {
        box-shadow: 0 -2px 5px rgba(0, 0, 0, 0.05);
    }
</style>
