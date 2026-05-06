import { FormEvent, useState } from "react";
import {
  Activity,
  AlertTriangle,
  CheckCircle2,
  Clipboard,
  Eraser,
  FileJson,
  Gauge,
  Loader2,
  Radar,
  Search
} from "lucide-react";
import { analyzeTransaction } from "./api";
import type { AnalyzeResponse, Flag, Verdict } from "./types";

const DEFAULT_RPC_URL = "https://api.mainnet-beta.solana.com";
const SAMPLE_SIGNATURE =
  "5KQ4Wqf8iJXq9gHkYx7Jw8d8Q1x4d7u1G5eXo2u1vQq3R2kJm8n1zQe8VbY7U3fQm2y9B3o6P4x5v6d7c8b9a";

const emptyResult: AnalyzeResponse = {
  vibe_score: 100,
  verdict: "clean",
  flags: []
};

function verdictLabel(verdict: Verdict) {
  return verdict.replaceAll("_", " ");
}

function severityClass(severity: number) {
  if (severity >= 40) return "severity high";
  if (severity >= 30) return "severity medium";
  return "severity low";
}

function ScoreDial({ result }: { result: AnalyzeResponse }) {
  const score = Math.max(0, Math.min(100, result.vibe_score));
  const angle = Math.round((score / 100) * 360);

  return (
    <section className="score-panel" aria-label="Analysis score">
      <div
        className="score-dial"
        style={{
          background: `conic-gradient(var(--score-good) ${angle}deg, var(--score-track) ${angle}deg)`
        }}
      >
        <div className="score-core">
          <Gauge size={22} aria-hidden="true" />
          <strong>{score}</strong>
          <span>vibe score</span>
        </div>
      </div>
      <div className={`verdict verdict-${result.verdict}`}>
        {result.verdict === "clean" ? (
          <CheckCircle2 size={18} aria-hidden="true" />
        ) : (
          <AlertTriangle size={18} aria-hidden="true" />
        )}
        <span>{verdictLabel(result.verdict)}</span>
      </div>
      <dl className="score-stats">
        <div>
          <dt>Flags</dt>
          <dd>{result.flags.length}</dd>
        </div>
        <div>
          <dt>Max severity</dt>
          <dd>{Math.max(0, ...result.flags.map((flag) => flag.severity))}</dd>
        </div>
      </dl>
    </section>
  );
}

function FlagList({ flags }: { flags: Flag[] }) {
  if (flags.length === 0) {
    return (
      <div className="empty-state">
        <CheckCircle2 size={20} aria-hidden="true" />
        <span>No flags raised.</span>
      </div>
    );
  }

  return (
    <div className="flag-list">
      {flags.map((flag, index) => (
        <article className="flag-row" key={`${flag.code}-${index}`}>
          <div>
            <h3>{flag.code}</h3>
            <p>{flag.message}</p>
          </div>
          <span className={severityClass(flag.severity)}>{flag.severity}</span>
        </article>
      ))}
    </div>
  );
}

export function App() {
  const [input, setInput] = useState("");
  const [rpcUrl, setRpcUrl] = useState(DEFAULT_RPC_URL);
  const [result, setResult] = useState<AnalyzeResponse>(emptyResult);
  const [status, setStatus] = useState("");
  const [error, setError] = useState("");
  const [isLoading, setIsLoading] = useState(false);
  const [activeTab, setActiveTab] = useState<"flags" | "json">("flags");

  async function handleAnalyze(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();

    const trimmedInput = input.trim();
    if (!trimmedInput) {
      setError("Transaction input is required.");
      setStatus("");
      return;
    }

    setIsLoading(true);
    setError("");
    setStatus("Analyzing");

    try {
      const data = await analyzeTransaction({
        input: trimmedInput,
        rpc_url: rpcUrl.trim() || null
      });
      setResult(data);
      setStatus("Complete");
      setActiveTab("flags");
    } catch (requestError) {
      setError(
        requestError instanceof Error ? requestError.message : "Analysis failed."
      );
      setStatus("");
    } finally {
      setIsLoading(false);
    }
  }

  function clearForm() {
    setInput("");
    setResult(emptyResult);
    setStatus("");
    setError("");
    setActiveTab("flags");
  }

  return (
    <main className="shell">
      <header className="topbar">
        <div className="brand-mark">
          <Radar size={24} aria-hidden="true" />
          <div>
            <h1>sol-sniffer</h1>
            <span>Solana transaction analyzer</span>
          </div>
        </div>
        <div className="health-pill">
          <Activity size={16} aria-hidden="true" />
          <span>API :3030</span>
        </div>
      </header>

      <div className="workspace">
        <form className="analyzer-panel" onSubmit={handleAnalyze}>
          <div className="field-grid">
            <label>
              <span>RPC URL</span>
              <input
                value={rpcUrl}
                onChange={(event) => setRpcUrl(event.target.value)}
                placeholder={DEFAULT_RPC_URL}
              />
            </label>
            <label>
              <span>Transaction input</span>
              <textarea
                value={input}
                onChange={(event) => setInput(event.target.value)}
                placeholder="Signature or base64 serialized VersionedTransaction"
              />
            </label>
          </div>

          <div className="action-row">
            <button className="primary-action" disabled={isLoading} type="submit">
              {isLoading ? (
                <Loader2 className="spin" size={18} aria-hidden="true" />
              ) : (
                <Search size={18} aria-hidden="true" />
              )}
              <span>Analyze</span>
            </button>
            <button
              className="icon-action"
              onClick={() => setInput(SAMPLE_SIGNATURE)}
              title="Load sample signature"
              type="button"
            >
              <Clipboard size={18} aria-hidden="true" />
            </button>
            <button
              className="icon-action"
              onClick={clearForm}
              title="Clear"
              type="button"
            >
              <Eraser size={18} aria-hidden="true" />
            </button>
            <span className={error ? "form-status error" : "form-status"}>
              {error || status}
            </span>
          </div>
        </form>

        <ScoreDial result={result} />

        <section className="results-panel" aria-label="Analysis results">
          <div className="tabs" role="tablist" aria-label="Result view">
            <button
              aria-selected={activeTab === "flags"}
              onClick={() => setActiveTab("flags")}
              role="tab"
              type="button"
            >
              <AlertTriangle size={16} aria-hidden="true" />
              <span>Flags</span>
            </button>
            <button
              aria-selected={activeTab === "json"}
              onClick={() => setActiveTab("json")}
              role="tab"
              type="button"
            >
              <FileJson size={16} aria-hidden="true" />
              <span>JSON</span>
            </button>
          </div>

          {activeTab === "flags" ? (
            <FlagList flags={result.flags} />
          ) : (
            <pre className="raw-json">{JSON.stringify(result, null, 2)}</pre>
          )}
        </section>
      </div>
    </main>
  );
}
