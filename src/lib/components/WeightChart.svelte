<script lang="ts">
    import { onMount, onDestroy } from "svelte";
    import {
        Chart,
        // --- 核心修正 #3：导入线图的核心控制器 ---
        LineController, // <--- 必须导入这个！
        Title,
        Tooltip,
        Legend,
        LineElement,
        LinearScale,
        PointElement,
        CategoryScale,
    } from "chart.js";

    // --- 核心修正 #3：注册这个控制器 ---
    Chart.register(
        LineController, // <--- 必须注册这个！
        Title,
        Tooltip,
        Legend,
        LineElement,
        LinearScale,
        PointElement,
        CategoryScale,
    );

    let { labels = [], dataPoints = [] } = $props<{
        labels: string[];
        dataPoints: number[];
    }>();

    let canvasElement: HTMLCanvasElement;
    let chartInstance: Chart | null = null;

    onMount(() => {
        chartInstance = new Chart(canvasElement, {
            type: "line", // 现在 Chart.js 知道 'line' 是什么了
            data: {
                labels: [],
                datasets: [
                    {
                        label: "体重 (kg)",
                        data: [],
                        borderColor: "rgb(59, 130, 246)",
                        backgroundColor: "rgba(59, 130, 246, 0.5)",
                        tension: 0.1,
                    },
                ],
            },
            options: {
                responsive: true,
                maintainAspectRatio: false,
                plugins: {
                    legend: { display: false },
                },
                scales: {
                    y: { beginAtZero: false },
                },
            },
        });
    });

    onDestroy(() => {
        chartInstance?.destroy();
    });

    $effect(() => {
        if (chartInstance) {
            chartInstance.data.labels = labels;
            chartInstance.data.datasets[0].data = dataPoints;
            chartInstance.update();
        }
    });
</script>

<div class="relative h-64">
    <canvas bind:this={canvasElement}></canvas>
</div>
