export interface SaveTimeState {
  month: number;
  day: number;
  hour: number;
  minute: number;
  weekday: number;
  minuteLength: number;
  globalTimer: number;
  copyFlag: boolean;
  copiedMonth: number;
  copiedDay: number;
  copiedHour: number;
  copiedMinute: number;
  systemYear: number;
  systemMonth: number;
  systemWeekday: number;
  systemDay: number;
  systemHour: number;
  systemMinute: number;
  systemSecond: number;
  systemMillisecond: number;
}

export type NumericTimeField = {
  [Key in keyof SaveTimeState]: SaveTimeState[Key] extends number ? Key : never;
}[keyof SaveTimeState];

export interface TimeInputField {
  key: NumericTimeField;
  id: string;
  min: number;
  max: number;
  digits: number;
  pad?: boolean;
}

export const TIME_INPUT_FIELDS: readonly TimeInputField[] = [
  { key: "month", id: "time-month-input", min: 1, max: 12, digits: 2, pad: true },
  { key: "day", id: "time-day-input", min: 1, max: 31, digits: 2, pad: true },
  { key: "hour", id: "time-hour-input", min: 0, max: 23, digits: 2, pad: true },
  { key: "minute", id: "time-minute-input", min: 0, max: 59, digits: 2, pad: true },
  { key: "minuteLength", id: "time-minute-length-input", min: 1, max: 4_294_967_295, digits: 10 },
  { key: "globalTimer", id: "game-duration-input", min: 0, max: 4_294_967_295, digits: 10 },
  { key: "copiedMonth", id: "time-copied-month-input", min: 1, max: 12, digits: 2, pad: true },
  { key: "copiedDay", id: "time-copied-day-input", min: 1, max: 31, digits: 2, pad: true },
  { key: "copiedHour", id: "time-copied-hour-input", min: 0, max: 23, digits: 2, pad: true },
  { key: "copiedMinute", id: "time-copied-minute-input", min: 0, max: 59, digits: 2, pad: true },
  { key: "systemYear", id: "time-system-year-input", min: 0, max: 65_535, digits: 5 },
  { key: "systemMonth", id: "time-system-month-input", min: 1, max: 12, digits: 2, pad: true },
  { key: "systemWeekday", id: "time-system-weekday-input", min: 0, max: 6, digits: 1 },
  { key: "systemDay", id: "time-system-day-input", min: 1, max: 31, digits: 2, pad: true },
  { key: "systemHour", id: "time-system-hour-input", min: 0, max: 23, digits: 2, pad: true },
  { key: "systemMinute", id: "time-system-minute-input", min: 0, max: 59, digits: 2, pad: true },
  { key: "systemSecond", id: "time-system-second-input", min: 0, max: 59, digits: 2, pad: true },
  { key: "systemMillisecond", id: "time-system-millisecond-input", min: 0, max: 999, digits: 3 },
];

const UINT8_FIELDS = [
  "month",
  "day",
  "hour",
  "minute",
  "weekday",
  "copiedMonth",
  "copiedDay",
  "copiedHour",
  "copiedMinute",
] as const;
const UINT16_FIELDS = [
  "systemYear",
  "systemMonth",
  "systemWeekday",
  "systemDay",
  "systemHour",
  "systemMinute",
  "systemSecond",
  "systemMillisecond",
] as const;

export function isSaveTimeState(value: unknown): value is SaveTimeState {
  if (!value || typeof value !== "object") {
    return false;
  }

  const state = value as Record<string, unknown>;
  if (typeof state.copyFlag !== "boolean") {
    return false;
  }

  return (
    Number.isInteger(state.minuteLength) &&
    Number(state.minuteLength) >= 0 &&
    Number(state.minuteLength) <= 4_294_967_295 &&
    Number.isInteger(state.globalTimer) &&
    Number(state.globalTimer) >= 0 &&
    Number(state.globalTimer) <= 4_294_967_295 &&
    UINT8_FIELDS.every(
      (field) =>
        Number.isInteger(state[field]) &&
        Number(state[field]) >= 0 &&
        Number(state[field]) <= 255,
    ) &&
    UINT16_FIELDS.every(
      (field) =>
        Number.isInteger(state[field]) &&
        Number(state[field]) >= 0 &&
        Number(state[field]) <= 65_535,
    )
  );
}

export function normalizeSaveTimeState(state: SaveTimeState): SaveTimeState {
  const normalized = { ...state };
  for (const field of TIME_INPUT_FIELDS) {
    normalized[field.key] = Math.min(
      field.max,
      Math.max(field.min, Math.round(normalized[field.key])),
    );
  }
  normalized.weekday = Math.min(7, Math.max(1, Math.round(normalized.weekday)));
  return normalized;
}

export function parseSaveTimeState(value: string | null): SaveTimeState | null {
  if (!value) {
    return null;
  }

  try {
    const parsed: unknown = JSON.parse(value);
    return isSaveTimeState(parsed)
      ? normalizeSaveTimeState(parsed)
      : null;
  } catch {
    return null;
  }
}
