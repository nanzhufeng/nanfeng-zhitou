export type MarketFileMetadata = {
  kind: "quote" | "session";
  effectiveMs: number;
  marketDate: string;
  offsetMinutes: number;
};

/** A local filing hint, not proof of a provider's timezone or market status. */
export function marketFileMetadata(raw: string, timezone: string): MarketFileMetadata | null {
  try {
    const value: unknown = JSON.parse(raw);
    if (!value || typeof value !== "object") return null;
    const row = value as Record<string, unknown>;
    if ((row.kind !== "quote" && row.kind !== "session") ||
      typeof row.effective_ms !== "number" || !Number.isSafeInteger(row.effective_ms) || row.effective_ms < 0) return null;
    const parts = new Intl.DateTimeFormat("en-US", {
      timeZone: timezone, timeZoneName: "shortOffset", year: "numeric", month: "2-digit", day: "2-digit",
    }).formatToParts(new Date(row.effective_ms));
    const part = (type: string) => parts.find(item => item.type === type)?.value;
    const zone = part("timeZoneName");
    const match = zone === "GMT" ? null : /^GMT([+-])(\d{1,2})(?::(\d{2}))?$/.exec(zone ?? "");
    if (!zone || (zone !== "GMT" && !match)) return null;
    const offsetMinutes = match ? (match[1] === "+" ? 1 : -1) * (Number(match[2]) * 60 + Number(match[3] ?? 0)) : 0;
    if (offsetMinutes < -840 || offsetMinutes > 840) return null;
    const year = part("year"), month = part("month"), day = part("day");
    if (!year || !month || !day) return null;
    return { kind: row.kind, effectiveMs: row.effective_ms,
      marketDate: `${year.padStart(4, "0")}-${month}-${day}`, offsetMinutes };
  } catch {
    return null;
  }
}
