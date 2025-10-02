new approach: two stacks

1. either leaf or need next to be pushed -> multiple workers
2. next has been pushed -> wait for completion -> one worker


maybe easier: go from iterative to recursive
-> iterative until stack size >= workers
-> each worker: recursively manage stack