import type { AnalyzeRequest, AnalyzeResponse } from "./types";

export async function analyzeTransaction(
  request: AnalyzeRequest
): Promise<AnalyzeResponse> {
  const response = await fetch("/analyze", {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify(request)
  });

  const body = await response.json().catch(() => null);
  if (!response.ok) {
    throw new Error(body?.error ?? body?.message ?? response.statusText);
  }

  return body as AnalyzeResponse;
}
