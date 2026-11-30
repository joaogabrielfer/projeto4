export function formatCurrency(priceCents: number): string {
  if (priceCents === 0) return 'Gratuito';
  return new Intl.NumberFormat('pt-BR', {
    style: 'currency',
    currency: 'BRL',
  }).format(priceCents / 100);
}

export function formatDateTime(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return iso;
  return new Intl.DateTimeFormat('pt-BR', {
    weekday: 'short',
    day: '2-digit',
    month: 'short',
    hour: '2-digit',
    minute: '2-digit',
  }).format(date);
}

export function toDatetimeLocalValue(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return '';
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}T${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

export function gameShareUrl(shareCode: string): string {
  return `${window.location.origin}/g/${shareCode}`;
}

export function gameStatusLabel(status: string): string {
  switch (status) {
    case 'open':
      return 'Aberta';
    case 'cancelled':
      return 'Cancelada';
    case 'finished':
      return 'Encerrada';
    default:
      return status;
  }
}

function capitalize(value: string): string {
  return value.charAt(0).toUpperCase() + value.slice(1);
}

function startOfDay(date: Date): number {
  const copy = new Date(date);
  copy.setHours(0, 0, 0, 0);
  return copy.getTime();
}

/** "Hoje", "Amanhã", "Ontem" or "Quinta, 28 de novembro". */
export function formatDayLabel(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return iso;
  const diff = Math.round((startOfDay(date) - startOfDay(new Date())) / 86_400_000);
  if (diff === 0) return 'Hoje';
  if (diff === 1) return 'Amanhã';
  if (diff === -1) return 'Ontem';
  const label = new Intl.DateTimeFormat('pt-BR', {
    weekday: 'long',
    day: 'numeric',
    month: 'long',
  }).format(date);
  return capitalize(label.replace('-feira', ''));
}

export function formatTime(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return '';
  return new Intl.DateTimeFormat('pt-BR', { hour: '2-digit', minute: '2-digit' }).format(date);
}

/** "Amanhã às 20:00" */
export function formatWhen(iso: string): string {
  return `${formatDayLabel(iso)} às ${formatTime(iso)}`;
}

export function dateBlock(iso: string): { day: string; month: string; weekday: string } {
  const date = new Date(iso);
  const fmt = (opts: Intl.DateTimeFormatOptions) =>
    new Intl.DateTimeFormat('pt-BR', opts).format(date).replace('.', '');
  return {
    day: String(date.getDate()),
    month: fmt({ month: 'short' }),
    weekday: fmt({ weekday: 'short' }),
  };
}

export function isPast(iso: string): boolean {
  return new Date(iso).getTime() < Date.now();
}
