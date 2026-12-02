export const MIN_FLOAT32 = -3.4028235e38;
const MAX_FLOAT32 = 3.4028235e38;
export const MAX_GAME_SPEED = 4;

export function isFiniteFloat32(value: unknown): value is number {
  return (
    typeof value === "number" &&
    Number.isFinite(value) &&
    value >= MIN_FLOAT32 &&
    value <= MAX_FLOAT32 &&
    Number.isFinite(Math.fround(value))
  );
}

export function isGameSpeed(value: unknown): value is number {
  return isFiniteFloat32(value) && value <= MAX_GAME_SPEED;
}
