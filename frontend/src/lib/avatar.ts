const PALETTE = [
  ['#E0F2FE', '#075985'],
  ['#DCFCE7', '#166534'],
  ['#FEF3C7', '#92400E'],
  ['#FCE7F3', '#9D174D'],
  ['#EDE9FE', '#5B21B6'],
  ['#FFEDD5', '#9A3412'],
  ['#CCFBF1', '#115E59'],
  ['#E0E7FF', '#3730A3'],
] as const;

export function initials(name: string): string {
  const parts = name.trim().split(/\s+/).filter(Boolean);
  if (parts.length === 0) return '?';
  const first = parts[0].charAt(0);
  const last = parts.length > 1 ? parts[parts.length - 1].charAt(0) : '';
  return (first + last).toUpperCase();
}

export function avatarColors(name: string): { bg: string; fg: string } {
  let hash = 0;
  for (const ch of name.trim().toLowerCase()) hash = (hash * 31 + ch.charCodeAt(0)) >>> 0;
  const [bg, fg] = PALETTE[hash % PALETTE.length];
  return { bg, fg };
}
