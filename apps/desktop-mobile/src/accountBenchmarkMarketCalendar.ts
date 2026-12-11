import usSessions from '../../../crates/core/src/us_cash_equity_sessions.json' with {type:'json'};

// Official full-day cash-equity closures. Keep half-day sessions eligible for a close.
// NYSE 2025–2026: https://ir.theice.com/press/news-details/2023/NYSE-Group-Announces-2024-2025-and-2026-Holiday-and-Early-Closings-Calendar/default.aspx
// Nasdaq 2025: https://www.nasdaqtrader.com/content/technicalsupport/2025tradingcalendar.pdf
// Nasdaq 2026: https://www.nasdaqtrader.com/Trader.aspx?id=Calendar
// Both exchanges closed 2025-01-09: https://www.nasdaqtrader.com/TraderNews.aspx?id=UTP2024-20
const usClosures = new Set(usSessions.closures);
// NYSE 2022–2024 full-day closures archived for historical charts.
// https://ir.theice.com/press/news-details/2021/NYSE-Group-Announces-2022-2023-and-2024-Holiday-and-Early-Closings-Calendar/default.aspx
const archivedUsClosures = new Set(usSessions.archived_closures);
export const isKnownUsCashEquityHoliday = (date: string, coverage: 'current'|'all' = 'current') =>
  usClosures.has(date) || (coverage === 'all' && archivedUsClosures.has(date));
// https://www.nyse.com/trade/hours-calendars and https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2026-69
const usEarlyCloses = new Set(usSessions.early_closes);
const usFullSession = {regularEnd:16*60,postEnd:20*60};
const usShortSession = {regularEnd:13*60,postEnd:17*60};
export const usCashEquitySessionEnds = (date: string) => usEarlyCloses.has(date) ? usShortSession : usFullSession;

// Shanghai: https://www.sse.com.cn/disclosure/announcement/general/c/c_20241223_10767108.shtml
// https://www.sse.com.cn/disclosure/announcement/general/c/c_20251222_10802507.shtml
// Shenzhen: https://www.szse.cn/disclosure/notice/general/t20241223_611283.html
// https://investor.szse.cn/disclosure/notice/general/t20251222_618087.html
const mainlandClosures = [
  ['2025-01-01', '2025-01-01'],
  ['2025-01-28', '2025-02-04'],
  ['2025-04-04', '2025-04-06'],
  ['2025-05-01', '2025-05-05'],
  ['2025-05-31', '2025-06-02'],
  ['2025-10-01', '2025-10-08'],
  ['2026-01-01', '2026-01-03'],
  ['2026-02-15', '2026-02-23'],
  ['2026-04-04', '2026-04-06'],
  ['2026-05-01', '2026-05-05'],
  ['2026-06-19', '2026-06-21'],
  ['2026-09-25', '2026-09-27'],
  ['2026-10-01', '2026-10-07'],
] as const;

/** PA timestamps encode the report's calendar label as UTC midnight. */
export function isBenchmarkMarketClosed(id: string, at: number): boolean {
  const us = id === 'sp500' || id === 'ndx';
  if ((!us && id !== 'csi300' && id !== 'sse') || !Number.isFinite(at)) return false;
  const sessionDate = new Date(at);
  const weekday = sessionDate.getUTCDay();
  if (weekday === 0 || weekday === 6) return true;
  const label = sessionDate.toISOString().slice(0, 10);
  return us ? isKnownUsCashEquityHoliday(label)
    : mainlandClosures.some(([from, to]) => from <= label && label <= to);
}
