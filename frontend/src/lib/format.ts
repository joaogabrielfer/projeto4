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
