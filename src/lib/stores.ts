// src/lib/stores.ts
import { writable } from "svelte/store";

// 定义用户的类型形状
export interface User {
  id: string;
  name: string;
}

// 创建一个可写的 store，初始值为 null (表示未登录)
export const currentUser = writable<User | null>(null);
