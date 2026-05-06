export type Verdict = "clean" | "mild_sus" | "sketchy" | "high_risk";

export type Flag = {
  code: string;
  severity: number;
  message: string;
};

export type AnalyzeResponse = {
  vibe_score: number;
  verdict: Verdict;
  flags: Flag[];
};

export type AnalyzeRequest = {
  input: string;
  rpc_url?: string | null;
};
