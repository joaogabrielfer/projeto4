export type ToastTone = 'success' | 'error' | 'info';

export interface Toast {
  id: number;
  tone: ToastTone;
  message: string;
}

class ToastStore {
  items = $state<Toast[]>([]);
  private seq = 0;

  push(message: string, tone: ToastTone = 'success', ttl = 3800): void {
    const id = ++this.seq;
    this.items = [...this.items.slice(-2), { id, tone, message }];
    setTimeout(() => this.dismiss(id), ttl);
  }

  success(message: string) {
    this.push(message, 'success');
  }

  error(message: string) {
    this.push(message, 'error', 5200);
  }

  dismiss(id: number): void {
    this.items = this.items.filter((t) => t.id !== id);
  }
}

export const toasts = new ToastStore();
