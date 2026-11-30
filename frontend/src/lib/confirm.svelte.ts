export interface ConfirmRequest {
  title: string;
  message: string;
  confirmLabel: string;
  cancelLabel?: string;
  tone?: 'default' | 'danger';
}

class ConfirmStore {
  request = $state<ConfirmRequest | null>(null);
  private resolver: ((value: boolean) => void) | null = null;

  ask(request: ConfirmRequest): Promise<boolean> {
    this.resolver?.(false);
    this.request = request;
    return new Promise((resolve) => {
      this.resolver = resolve;
    });
  }

  settle(value: boolean): void {
    this.resolver?.(value);
    this.resolver = null;
    this.request = null;
  }
}

export const confirmDialog = new ConfirmStore();
