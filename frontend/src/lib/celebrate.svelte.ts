class CelebrateStore {
  burst = $state(0);
  fire(): void {
    this.burst += 1;
  }
}

export const celebrate = new CelebrateStore();
