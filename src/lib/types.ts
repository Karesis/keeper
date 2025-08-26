// src/lib/types.ts

export interface WeightRecord {
  id: string;
  weight: number;
  date: string;
  notes?: string; // notes 是可选的
}

// 添加这行代码，它不会产生任何副作用，
// 但会向 TypeScript 明确地声明这个文件是一个模块。
export {};
