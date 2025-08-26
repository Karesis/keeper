<!-- src/routes/+page.svelte -->
<script lang="ts">
    import Database from "@tauri-apps/plugin-sql";
    import { v4 as uuidv4 } from "uuid";
    import { onMount } from "svelte";
    import type { WeightRecord } from "$lib/types";
    import WeightChart from "$lib/components/WeightChart.svelte";

    // --- 状态变量 ---
    let isLoading = true;
    let records: WeightRecord[] = [];
    let weightInput: number | null = null;
    let dateInput: string = new Date().toISOString().split("T")[0];
    let notesInput: string = "";
    let statusMessage: string = "";
    // 2. 使用响应式声明，从 records 自动派生出图表数据
    // 注意：图表需要数据按时间正序排列，而我们的查询是倒序的，所以需要 .reverse()
    $: reversedRecords = [...records].reverse();
    $: chartLabels = reversedRecords.map((r) => r.date);
    $: chartDataPoints = reversedRecords.map((r) => r.weight);

    // --- 核心函数 ---
    async function fetchRecords() {
        try {
            const db = await Database.load("sqlite:keeper.db");
            records = await db.select<WeightRecord[]>(
                "SELECT * FROM weight_records ORDER BY date DESC",
            );
        } catch (error) {
            console.error("获取记录时出错:", error);
            statusMessage = "加载历史记录失败。";
        }
    }

    async function addWeightRecord() {
        if (!weightInput || weightInput <= 0) {
            statusMessage = "请输入一个有效的体重！";
            return;
        }

        isLoading = true;
        statusMessage = "";

        try {
            const db = await Database.load("sqlite:keeper.db");
            const newId = uuidv4();

            await db.execute(
                "INSERT into weight_records (id, weight, date, notes) VALUES ($1, $2, $3, $4)",
                [newId, weightInput, dateInput, notesInput],
            );

            statusMessage = `成功记录 ${dateInput} 的体重: ${weightInput} kg`;
            weightInput = null;
            notesInput = "";

            await fetchRecords();
        } catch (error) {
            // 这是我们修改过的、更稳健的错误处理块
            console.error("保存时捕获到错误:", error);

            // 无论错误是什么类型，都先把它转换成字符串
            const errorMessage = String(error);

            // 然后用这个字符串来进行判断
            if (errorMessage.includes("UNIQUE constraint failed")) {
                statusMessage = `错误: ${dateInput} 已经有记录了。`;
            } else {
                // 对于其他所有错误，我们可以直接显示错误信息以方便调试
                statusMessage = `保存失败: ${errorMessage}`;
            }
        } finally {
            isLoading = false;
        }
    }

    // 1. 新增删除记录的函数
    async function deleteRecord(id: string) {
        // 增加一个确认步骤，防止误删
        if (!confirm("确定要删除这条记录吗？")) {
            return;
        }

        isLoading = true;
        statusMessage = "";

        try {
            const db = await Database.load("sqlite:keeper.db");
            await db.execute("DELETE FROM weight_records WHERE id = $1", [id]);

            statusMessage = "记录已删除。";
            await fetchRecords(); // 刷新列表
        } catch (error) {
            const errorMessage = String(error);
            console.error("删除时捕获到错误:", errorMessage);
            statusMessage = `删除失败: ${errorMessage}`;
        } finally {
            isLoading = false;
        }
    }

    onMount(async () => {
        await fetchRecords();
        isLoading = false;
    });
</script>

<!-- HTML 模板部分保持不变 -->
<div class="p-4 space-y-8 flex flex-col items-center">
    <!-- 3. 将图表组件放在这里 -->
    <div class="w-full max-w-md p-4 bg-white rounded-lg shadow-md">
        <h3 class="text-lg font-semibold text-gray-800 mb-4 text-center">
            体重趋势
        </h3>
        {#if records.length > 1}
            <WeightChart labels={chartLabels} dataPoints={chartDataPoints} />
        {:else}
            <p
                class="text-center text-gray-500 h-64 flex items-center justify-center"
            >
                记录两条或以上数据后，将在此处显示趋势图。
            </p>
        {/if}
    </div>
    <!-- 表单部分 -->
    <div class="p-8 bg-white rounded-lg shadow-md w-full max-w-md">
        <h2 class="text-xl font-bold text-center mb-6">记录体重</h2>
        <div class="flex flex-col gap-4">
            <div>
                <label
                    for="weight"
                    class="block text-sm font-medium text-gray-700"
                    >体重 (kg)</label
                >
                <input
                    id="weight"
                    type="number"
                    placeholder="例如: 75.5"
                    bind:value={weightInput}
                    class="mt-1 block w-full px-3 py-2 bg-white border border-gray-300 rounded-md shadow-sm placeholder-gray-400 focus:outline-none focus:ring-blue-500 focus:border-blue-500"
                />
            </div>
            <div>
                <label
                    for="date"
                    class="block text-sm font-medium text-gray-700">日期</label
                >
                <input
                    id="date"
                    type="date"
                    bind:value={dateInput}
                    class="mt-1 block w-full px-3 py-2 bg-white border border-gray-300 rounded-md shadow-sm focus:outline-none focus:ring-blue-500 focus:border-blue-500"
                />
            </div>
            <div>
                <label
                    for="notes"
                    class="block text-sm font-medium text-gray-700"
                    >备注 (可选)</label
                >
                <textarea
                    id="notes"
                    bind:value={notesInput}
                    rows="2"
                    placeholder="今天感觉怎么样？"
                    class="mt-1 block w-full px-3 py-2 bg-white border border-gray-300 rounded-md shadow-sm placeholder-gray-400 focus:outline-none focus:ring-blue-500 focus:border-blue-500"
                ></textarea>
            </div>
            <button
                on:click={addWeightRecord}
                disabled={isLoading}
                class="w-full bg-blue-600 text-white font-semibold py-2 px-4 rounded-md hover:bg-blue-700 transition-colors duration-300 disabled:bg-gray-400 disabled:cursor-not-allowed"
            >
                {isLoading ? "处理中..." : "保存记录"}
            </button>
        </div>

        {#if statusMessage}
            <p
                class="mt-4 text-center text-sm"
                class:text-red-600={statusMessage.includes("错误") ||
                    statusMessage.includes("失败")}
                class:text-green-600={statusMessage.includes("成功")}
            >
                {statusMessage}
            </p>
        {/if}
    </div>
    <!-- 历史记录列表 -->
    <div class="w-full max-w-md">
        <h3 class="text-lg font-semibold text-gray-800 mb-4">历史记录</h3>
        <div class="space-y-3">
            {#if isLoading && records.length === 0}
                <p class="text-center text-gray-500 py-4">正在加载记录...</p>
            {:else if records.length === 0}
                <p class="text-center text-gray-500 py-4">还没有任何记录。</p>
            {:else}
                {#each records as record (record.id)}
                    <div
                        class="bg-white p-4 rounded-lg shadow flex justify-between items-center transition-all duration-300"
                    >
                        <div>
                            <p class="font-mono text-gray-800">{record.date}</p>
                            <p class="text-2xl font-bold text-blue-600">
                                {record.weight}
                                <span
                                    class="text-base font-normal text-gray-500"
                                    >kg</span
                                >
                            </p>
                            {#if record.notes}
                                <p class="text-sm text-gray-500 mt-1 italic">
                                    "{record.notes}"
                                </p>
                            {/if}
                        </div>
                        <!-- 2. 添加删除按钮 -->
                        <button
                            on:click={() => deleteRecord(record.id)}
                            disabled={isLoading}
                            class="text-red-500 hover:text-red-700 disabled:text-gray-400 p-2 rounded-full transition-colors"
                            aria-label="删除记录"
                        >
                            <!-- 使用 SVG 图标来表示删除 -->
                            <svg
                                xmlns="http://www.w3.org/2000/svg"
                                class="h-6 w-6"
                                fill="none"
                                viewBox="0 0 24 24"
                                stroke="currentColor"
                                stroke-width="2"
                            >
                                <path
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                    d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16"
                                />
                            </svg>
                        </button>
                    </div>
                {/each}
            {/if}
        </div>
    </div>
</div>
