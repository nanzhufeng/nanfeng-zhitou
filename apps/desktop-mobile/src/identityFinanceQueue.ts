export function createIdentityFinanceQueue() {
  let tail: Promise<unknown> = Promise.resolve();
  let generation = 0;
  return {
    invalidate() { generation++; },
    enqueue<T>(work: () => Promise<T>): Promise<T> {
      const requestedGeneration = generation;
      const task = tail.then(() => {
        if (requestedGeneration !== generation) throw new Error("身份已切换，排队的账本请求已取消；请重新进入后读取。");
        return work();
      });
      tail = task.then(() => undefined, () => undefined);
      return task;
    },
  };
}
