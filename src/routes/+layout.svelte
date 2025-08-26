<script lang="ts">
    import Header from "$lib/components/Header.svelte";
    import BottomNav from "$lib/components/BottomNav.svelte";
    import "../app.css";
</script>

<div class="bg-gray-50 min-h-screen">
    <Header />

    <main class="pt-14 pb-16">
        <slot />
    </main>

    <BottomNav />
</div>
