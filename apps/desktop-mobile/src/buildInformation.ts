export type BuildInfo = {
  appVersion?: string | null;
  buildNumber?: number | null;
  gitCommit?: string;
  platform?: string;
  sourceState?: string;
  buildEpochSeconds?: string;
};

const versionPattern = /^\d+\.\d+\.\d+(?:-[0-9a-z.-]{1,40})?(?:\+[0-9a-z.-]{1,40})?$/i;
const platformNames: Record<string, string> = {
  android: 'Android',
  windows: 'Windows',
  macos: 'macOS',
  linux: 'Linux',
  ios: 'iOS',
};

export function readBuildInformation(info?: BuildInfo | null) {
  const version = typeof info?.appVersion === 'string' && versionPattern.test(info.appVersion)
    ? info.appVersion : null;
  const platform = info?.platform ?? '';
  const buildNumber = info?.buildNumber;
  const commit = typeof info?.gitCommit === 'string' && /^[0-9a-f]{40}$/i.test(info.gitCommit)
    ? info.gitCommit : null;
  const epoch = info?.buildEpochSeconds;
  const date = typeof epoch === 'string' && /^\d{10}$/.test(epoch)
    ? new Date(Number(epoch) * 1000) : null;

  return {
    platform: Object.hasOwn(platformNames, platform) ? platformNames[platform] : null,
    version,
    androidBuild: platform === 'android' && typeof buildNumber === 'number'
      && Number.isSafeInteger(buildNumber) && buildNumber > 0 && buildNumber <= 2_100_000_000
      ? String(buildNumber) : null,
    commit,
    date,
    sourceState: info?.sourceState === 'dirty' ? '含未提交改动；不能仅凭该提交重建本构建。'
      : info?.sourceState === 'clean' ? '构建时工作区干净' : null,
  };
}

export function localBuildTime(date: Date): string {
  const pad = (value: number) => String(value).padStart(2, '0');
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())} ${pad(date.getHours())}:${pad(date.getMinutes())}`;
}
