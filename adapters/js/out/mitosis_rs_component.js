"use components";
const $cm$RESOURCE_TABLE_FLAG = 1 << 30;
function $cm$checkedEntryValue(context, table, handle, scope) {
	const value = table[handle * 2 + 1];
	if (value === void 0 || (scope & 0x40000000) !== 0) {
		const owner = table._resourcePeers?.find((peer) => peer[handle * 2 + 1] !== void 0 && (peer[handle * 2] & 0x40000000) === 0);
		if (owner) throw new context.RuntimeError(`handle index ${handle} used with the wrong type, expected ${table._resourceKind} but found a different ${owner._resourceKind}`);
		throw new context.RuntimeError(`unknown handle index ${handle >>> 0}`);
	}
	return value;
}
function $cm$promiseWithResolvers() {
	if (Promise.withResolvers) return Promise.withResolvers();
	let resolve;
	let reject;
	return {
		promise: new Promise((res, rej) => {
			resolve = res;
			reject = rej;
		}),
		resolve,
		reject
	};
}
function $cm$isPromiseLike(value) {
	return value !== null && (typeof value === "object" || typeof value === "function") && typeof value.then === "function";
}
function $cm$withConstructorStatics(constructor, statics) {
	Object.defineProperties(constructor, statics);
	return constructor;
}
function $cm$onNextMacrotask(callback) {
	if (typeof MessageChannel === "function") {
		const channel = new MessageChannel();
		let cancelled = false;
		channel.port1.onmessage = () => {
			channel.port1.close();
			if (!cancelled) callback();
		};
		channel.port2.postMessage(null);
		return () => {
			cancelled = true;
			channel.port1.close();
		};
	}
	const handle = setTimeout(callback, 0);
	return () => clearTimeout(handle);
}
const $cm$reportTrap = (context, err) => {
	const { storeTrap, RuntimeError } = context;
	if (storeTrap.onTrap === null || storeTrap.stopped) return;
	if (!(err instanceof RuntimeError) || storeTrap.trapsReported.has(err)) return;
	storeTrap.trapsReported.add(err);
	const trap = $cm$normalizeCoreTrap(context.normalization, err);
	try {
		storeTrap.onTrap(trap);
	} catch (e) {
		queueMicrotask(() => {
			throw e;
		});
	}
};
function $cm$isIdle(context) {
	if (context.storeTrap.error !== null) return true;
	for (const [componentIdx, metas] of context.tasks) if (componentIdx !== -1 && metas.length > 0) return false;
	return true;
}
const $cm$checkIdle = (context) => {
	context.checkCalls?.();
	const { idleWaiters } = context.storeAsyncState;
	if (idleWaiters.size === 0 || !$cm$isIdle(context)) return;
	const waiters = [...idleWaiters];
	idleWaiters.clear();
	for (const resolve of waiters) resolve();
};
const $cm$whenIdle = (context) => {
	if ($cm$isIdle(context)) return Promise.resolve();
	return new Promise((resolve) => {
		context.storeAsyncState.idleWaiters.add(resolve);
	});
};
const $cm$stopInstance = (context) => {
	const { storeTrap, storeAsyncState, asyncState, symbolDispose } = context;
	if (storeTrap.stopped) return;
	storeTrap.stopped = true;
	const err = new context.RuntimeError("component instance has been stopped");
	storeTrap.error ??= err;
	clearTimeout(storeAsyncState.deadlockCheck);
	storeAsyncState.deadlockCheck = null;
	for (const state of asyncState.values()) state.markTrapped(err);
	for (const reject of storeTrap.stopWaiters) reject(err);
	storeTrap.stopWaiters.clear();
	const pending = [...context.tasks.values()].flat().map((meta) => meta.task);
	for (const task of pending) task.stop(err);
	for (const state of asyncState.values()) state.stop();
	const errors = [];
	for (const channels of context.channels) for (let i = 2, data = channels.data(); i < data.length; i += 2) {
		const channel = data[i];
		if (channel === void 0 || channel === context.RepTable.FREE) continue;
		try {
			channel.onInstanceStop?.();
		} catch (e) {
			errors.push(e);
		}
	}
	const resources = new Set();
	for (const { handles, captures } of storeTrap.resourceTables) for (let i = 2; i < handles.length; i += 2) {
		if ((handles[i] & $cm$tableFlag) !== 0 || !(handles[i + 1] >= $cm$tableOwn)) continue;
		const resource = captures.get(handles[i + 1] - $cm$tableOwn);
		if (resource !== void 0) resources.add(resource);
	}
	for (const { captures } of storeTrap.resourceTables) captures.clear();
	storeTrap.resourceTables.length = 0;
	for (const resource of resources) {
		if (storeTrap.disposed.has(resource)) continue;
		try {
			resource[symbolDispose]?.();
		} catch (error) {
			errors.push(error);
		}
	}
	if (errors.length) throw new AggregateError(errors, "failed to dispose stopped instance resources");
};
const $cm$initializeStoreTrap = (onTrap = null) => ({
	error: null,
	stopped: false,
	resourceTables: [],
	stopWaiters: new Set(),
	disposed: new WeakSet(),
	onTrap,
	trapsReported: new WeakSet()
});
const $cm$initializeCoreTrapMessages = (messages) => new Map(Object.entries(messages));
function $cm$normalizeCoreTrap(context, err) {
	const { RuntimeError, messages: trapMessages } = context;
	if (!(err instanceof RuntimeError)) return err;
	const message = trapMessages.get(err.message);
	if (message !== void 0) err.message = message;
	return err;
}
function $cm$describeTask(task) {
	return {
		taskID: task.id(),
		componentIdx: task.componentIdx(),
		state: task.taskState(),
		rootTaskID: task.getRootTask().id()
	};
}
function $cm$attachDeadlockDetail(err, pendingHostOperations, suspendedTasks, exitedTasks, unresolvedRoots) {
	err.deadlockDetail = {
		pendingHostOperations,
		suspendedTasks: [...suspendedTasks].map($cm$describeTask),
		exitedTasks: [...exitedTasks].map($cm$describeTask),
		unresolvedRootTaskIDs: [...unresolvedRoots].map((root) => root.id())
	};
}
function $cm$checkForDeadlock(context) {
	const { storeAsyncState, storeTrap, asyncState } = context;
	if (storeAsyncState.deadlockCheck !== null || storeTrap.error !== null) return;
	storeAsyncState.deadlockCheck = setTimeout(() => {
		storeAsyncState.deadlockCheck = null;
		if (storeTrap.error !== null) return;
		if ($cm$currentSyncCall(storeAsyncState) !== void 0) {
			$cm$checkSyncCallBlocked(context);
			return;
		}
		if (storeAsyncState.pendingHostOperations > 0) return;
		for (const state of asyncState.values()) if (state.hasPendingSchedulerWork()) {
			state.runTickLoop();
			return;
		}
		$cm$trapBlockedStore(context, void 0);
	}, 0);
}
function $cm$currentSyncCall(storeAsyncState) {
	const call = storeAsyncState.syncCalls.at(-1);
	if (call === void 0 || call.task.isResolvedState() || call.task.isRejected()) return;
	return call;
}
function $cm$checkSyncCallBlocked(context) {
	const { storeAsyncState, storeTrap, asyncState } = context;
	if (storeTrap.error !== null || storeTrap.stopped) return false;
	const call = $cm$currentSyncCall(storeAsyncState);
	if (call === void 0) return false;
	const hostOperations = storeAsyncState.hostOperationsByComponent;
	if (hostOperations?.has(call.componentIdx) || hostOperations?.has(-1)) return false;
	for (const state of asyncState.values()) {
		if (state.componentIdx() === call.componentIdx && state.hasSyncCallCandidate()) return false;
		if (state.hasRunningStackWithin(call)) return false;
	}
	$cm$trapBlockedStore(context, call);
	return true;
}
function $cm$trapBlockedStore(context, syncCall) {
	const { RuntimeError, storeAsyncState, storeTrap, asyncState } = context;
	const suspendedTasks = new Set();
	for (const state of asyncState.values()) for (const meta of state.suspendedTaskMetas()) suspendedTasks.add(meta.task);
	const unresolvedRoots = new Set();
	for (const task of suspendedTasks) {
		const root = task.getRootTask();
		if (!root.isResolvedState()) unresolvedRoots.add(root);
	}
	const exitedTasks = new Set();
	for (const state of asyncState.values()) for (const task of state.unresolvedExitedTasks()) {
		exitedTasks.add(task);
		unresolvedRoots.add(task.getRootTask());
	}
	if (syncCall !== void 0) unresolvedRoots.add(syncCall.task.getRootTask());
	if (unresolvedRoots.size === 0) return;
	const err = new RuntimeError(syncCall === void 0 ? "wasm trap: deadlock detected: event loop cannot make further progress" : "cannot block a synchronous task before returning");
	$cm$attachDeadlockDetail(err, storeAsyncState.pendingHostOperations, suspendedTasks, exitedTasks, unresolvedRoots);
	storeTrap.error = err;
	for (const root of unresolvedRoots) {
		root.setErrored(err);
		root.reject(err);
	}
	for (const task of [...suspendedTasks, ...exitedTasks]) if (!task.isResolvedState() && unresolvedRoots.has(task.getRootTask())) {
		task.setErrored(err);
		task.reject(err);
	}
	for (const state of asyncState.values()) state.markTrapped(err);
	for (const state of asyncState.values()) {
		state.abandonLockWaiters();
		state.abandonEntrySlotWaiters();
	}
	for (const state of asyncState.values()) state.runTickLoop();
}
function $cm$isWithinSyncCall(task, call) {
	let current = task;
	for (;;) {
		if (current === call.task || current.componentIdx() === call.componentIdx) return true;
		const subtask = current.getParentSubtask();
		if (!subtask || subtask.isAsync) return false;
		current = subtask.getParentTask();
	}
}
function $cm$trackHostOperation(context, operation, componentIdx) {
	const { storeAsyncState, asyncState, symbolDispose, storeTrap } = context;
	if (storeTrap.stopped) throw storeTrap.error;
	const result = operation();
	if (!$cm$isPromiseLike(result)) {
		if (storeTrap.stopped) throw storeTrap.error;
		return result;
	}
	return $cm$trackHostPromise(context, result, storeTrap, storeAsyncState, asyncState, symbolDispose, componentIdx);
}
function $cm$trackHostPromise(context, result, storeTrap, storeAsyncState, asyncState, symbolDispose, componentIdx) {
	storeAsyncState.pendingHostOperations++;
	const owner = componentIdx ?? -1;
	const byComponent = storeAsyncState.hostOperationsByComponent ??= new Map();
	byComponent.set(owner, (byComponent.get(owner) ?? 0) + 1);
	let rejectStopped;
	const stopped = new Promise((_, reject) => {
		rejectStopped = reject;
	});
	storeTrap.stopWaiters.add(rejectStopped);
	if (storeTrap.stopped) rejectStopped(storeTrap.error);
	const tracked = Promise.race([result, stopped]).finally(() => {
		storeTrap.stopWaiters.delete(rejectStopped);
		storeAsyncState.pendingHostOperations--;
		const remaining = (byComponent.get(owner) ?? 0) - 1;
		if (remaining > 0) byComponent.set(owner, remaining);
		else byComponent.delete(owner);
		if (storeAsyncState.pendingHostOperations < 0) throw new Error("negative pending host operation count");
		if (!storeAsyncState.hostWakeupScheduled) {
			storeAsyncState.hostWakeupScheduled = true;
			queueMicrotask(() => {
				storeAsyncState.hostWakeupScheduled = false;
				if (storeTrap.stopped) return;
				for (const state of asyncState.values()) state.runTickLoop();
				$cm$checkForDeadlock(context);
			});
		}
	});
	for (const sym of [Symbol.asyncDispose, symbolDispose]) if (typeof sym === "symbol" && typeof result[sym] === "function") tracked[sym] = () => result[sym]();
	return tracked;
}
function $cm$checkMayLeave(context, componentIdx) {
	const { RuntimeError, instanceFlags } = context;
	if (instanceFlags.get(componentIdx)?.value !== 1) throw new RuntimeError("cannot leave component instance");
}
function $cm$guardMayLeave(context, componentIdx, fn) {
	return function(...args) {
		$cm$checkMayLeave(context, componentIdx);
		return fn.apply(this, args);
	};
}
function $cm$recordTrap(context, componentIdx, err, convertsRangeErrors = false) {
	const { RuntimeError, registers: currentTaskMeta } = context;
	if (convertsRangeErrors && err instanceof RangeError) err = new RuntimeError("out of bounds memory access");
	if (err instanceof RuntimeError) {
		const idx = componentIdx ?? currentTaskMeta.current?.componentIdx;
		if (idx !== void 0 && idx !== null) $cm$getOrCreateAsyncState(context.lookup, idx).markTrapped(err);
	}
	return err;
}
function $cm$guardTrap(context, componentIdx, fn, convertsRangeErrors = false) {
	return function(...args) {
		try {
			return fn.apply(this, args);
		} catch (err) {
			throw $cm$recordTrap(context, componentIdx, err, convertsRangeErrors);
		}
	};
}
function $cm$getOrCreateAsyncState(context, componentIdx) {
	const { asyncState, ComponentAsyncState } = context;
	let state = asyncState.get(componentIdx);
	if (state === void 0 && !asyncState.has(componentIdx)) {
		state = new ComponentAsyncState({ componentIdx });
		asyncState.set(componentIdx, state);
	}
	return state;
}
const $cm$TICK_DONE = "done";
const $cm$TICK_RESUMED = "resumed";
const $cm$TICK_IDLE = "idle";
const $cm$IDLE_POLL_MS = 10;
function $cm$afterDelay(callback, ms) {
	const handle = setTimeout(callback, ms);
	return () => clearTimeout(handle);
}
function $cm$defineComponentAsyncState() {
	return class ComponentAsyncState {
		#$16;
		static EVENT_HANDLER_EVENTS = ["backpressure-change"];
		static TickResult = {
			DONE: $cm$TICK_DONE,
			RESUMED: $cm$TICK_RESUMED,
			IDLE: $cm$TICK_IDLE
		};
		#$15;
		#$b = false;
		#$8d;
		#$4f = null;
		#$50 = [];
		#$56 = 0;
		#$21 = null;
		#$24 = [];
		#$23 = null;
		#$4e = false;
		#$62 = 0;
		#$8b = new Map();
		#$96 = new Set();
		#$26 = null;
		#$95 = false;
		#$94 = null;
		#$3 = 0;
		#$4 = 0n;
		#$31 = [];
		#$54 = 0n;
		#$92 = null;
		#$57;
		#$51 = true;
		handles;
		subtasks;
		threads;
		constructor(context, args) {
			this.#$16 = context;
			this.#$15 = args.componentIdx;
			this.handles = new this.#$16.RepTable({
				target: `component [${this.#$15}] handles (waitable objects)`,
				space: $cm$getHandleIndexSpace(this.#$16.indexSpaces, this.#$15)
			});
			this.subtasks = new this.#$16.RepTable({ target: `component [${this.#$15}] subtasks` });
			this.threads = new this.#$16.RepTable({ target: `component [${this.#$15}] threads` });
		}
		componentIdx() {
			return this.#$15;
		}
		get mayLeave() {
			const flags = this.#$16.instanceFlags.get(this.#$15);
			return flags === void 0 ? this.#$51 : flags.value === 1;
		}
		set mayLeave(value) {
			if (typeof value !== "boolean") throw new TypeError("mayLeave must be a boolean");
			this.#$51 = value;
			const flags = this.#$16.instanceFlags.get(this.#$15);
			if (flags !== void 0) flags.value = value ? 1 : 0;
		}
		errored() {
			return this.#$26 !== null;
		}
		setErrored(err) {
			if (this.#$26) return;
			if (!err) err = Object.assign(new Error("error elswehere (see other component instance error)"), { componentIdx: this.#$15 });
			this.#$26 = err;
		}
		markTrapped(err) {
			if (!(err instanceof this.#$16.RuntimeError)) return false;
			const trap = $cm$normalizeCoreTrap(this.#$16.normalization, err);
			this.#$95 = true;
			if (this.#$94 === null) this.#$94 = trap;
			if (this.#$16.storeTrap.error === null) this.#$16.storeTrap.error = trap;
			this.#$16.reportTrap?.(trap);
			this.#$16.checkIdle?.();
			return true;
		}
		isTrapped() {
			return this.#$95;
		}
		throwIfInterrupted() {
			if (this.#$16.storeTrap.stopped) throw this.#$16.storeTrap.error;
			if (this.#$95) throw this.#$94 ?? new this.#$16.RuntimeError(this.#$16.cannotEnter);
		}
		throwIfTrapped() {
			if (this.#$16.storeTrap.stopped) throw this.#$16.storeTrap.error;
			if (this.#$95) throw new this.#$16.RuntimeError(this.#$16.cannotEnter);
		}
		callingSyncImport(val) {
			if (val === void 0) return this.#$b;
			if (typeof val !== "boolean") throw new TypeError("invalid setting for async import");
			const prev = this.#$b;
			this.#$b = val;
			if (prev === true && this.#$b === false) this.#notifySyncImportEnd();
		}
		#notifySyncImportEnd() {
			const existing = this.#$8d;
			this.#$8d = void 0;
			existing?.resolve();
		}
		async waitForSyncImportCallEnd() {
			await (this.#$8d ??= $cm$promiseWithResolvers()).promise;
		}
		setBackpressure(v) {
			this.#$3 = v;
			for (const handler of this.#$31.filter((handler) => handler.event === "backpressure-change")) handler.fn(v);
			return this.#$3;
		}
		getBackpressure() {
			return this.#$3;
		}
		incrementBackpressure() {
			const current = this.#$3;
			if (current < 0 || current > 2 ** 16) throw new Error(`invalid current backpressure value [${current}]`);
			const newValue = this.getBackpressure() + 1;
			if (newValue >= 2 ** 16) throw new this.#$16.RuntimeError("backpressure counter overflow");
			return this.setBackpressure(newValue);
		}
		decrementBackpressure() {
			const current = this.#$3;
			if (current < 0 || current > 2 ** 16) throw new Error(`invalid current backpressure value [${current}]`);
			const newValue = current - 1;
			if (newValue < 0) throw new this.#$16.RuntimeError("backpressure counter underflow");
			return this.setBackpressure(newValue);
		}
		hasBackpressure() {
			return this.#$3 > 0;
		}
		waitForBackpressure() {
			if (!this.hasBackpressure()) return Promise.resolve(null);
			this.addBackpressureWaiter();
			return new Promise((resolve) => {
				let pending = true;
				const handlerID = this.registerHandler({
					event: "backpressure-change",
					fn: (bp) => {
						if (bp !== 0 || !pending) return;
						pending = false;
						this.removeHandler({
							event: "backpressure-change",
							handlerID
						});
						this.removeBackpressureWaiter();
						resolve(null);
					}
				});
			});
		}
		registerHandler(args) {
			const { event, fn } = args;
			if (!event) throw new Error("missing handler event");
			if (!fn) throw new Error("missing handler fn");
			if (!ComponentAsyncState.EVENT_HANDLER_EVENTS.includes(event)) throw new Error(`unrecognized event handler [${event}]`);
			const handlerID = this.#$54++;
			this.#$31.push({
				id: handlerID,
				fn,
				event
			});
			return handlerID;
		}
		removeHandler(args) {
			const { event, handlerID } = args;
			this.#$31 = this.#$31.filter((handler) => handler.event !== event || handler.id !== handlerID);
		}
		getBackpressureWaiters() {
			return this.#$4;
		}
		addBackpressureWaiter() {
			this.#$4++;
		}
		removeBackpressureWaiter() {
			this.#$4--;
			if (this.#$4 < 0) throw new Error("unexepctedly negative number of backpressure waiters");
		}
		isExclusivelyLocked() {
			return this.#$4f !== null;
		}
		exclusivelyLockedBy(taskID) {
			return this.#$4f === taskID;
		}
		exclusiveLock(taskID) {
			if (taskID === void 0 || taskID === null) throw new Error("exclusive lock requires the acquiring task id");
			if (this.#$4f !== null) throw new Error(`component [${this.#$15}] exclusive lock held by task [${this.#$4f}], requested by [${taskID}]`);
			this.#$4f = taskID;
		}
		acquireExclusiveLock(taskID) {
			if (taskID === void 0 || taskID === null) throw new Error("exclusive lock requires the acquiring task id");
			if (this.#$4f === null) {
				this.#$4f = taskID;
				return;
			}
			if (this.#$4f === taskID) throw new Error(`task [${taskID}] already holds the lock for component [${this.#$15}]`);
			return new Promise((resolve) => {
				this.#$50.push({
					taskID,
					resolve
				});
			});
		}
		numWaitingToEnter() {
			return this.#$56;
		}
		addWaitingToEnter() {
			this.#$56++;
		}
		removeWaitingToEnter() {
			if (this.#$56 === 0) throw new Error("unexpectedly negative number of tasks waiting to enter");
			this.#$56--;
		}
		hasEnteringTask() {
			return this.#$21 !== null;
		}
		entrySlotBusy(taskID) {
			if (this.#$21 !== null) return true;
			if (this.#$23 !== null) return this.#$23 !== taskID;
			return this.#$24.length > 0;
		}
		waitForEntrySlot(taskID) {
			return new Promise((resolve) => {
				this.#$24.push({
					taskID,
					resolve
				});
			});
		}
		passEntrySlot(taskID) {
			if (this.#$23 !== taskID) return false;
			this.#$23 = null;
			this.#handOffEntrySlot();
			return true;
		}
		#handOffEntrySlot() {
			if (this.#$21 !== null || this.#$23 !== null) return;
			const next = this.#$24.shift();
			if (!next) {
				if (this.#$8b.size > 0) this.runTickLoop();
				return;
			}
			this.#$23 = next.taskID;
			next.resolve();
		}
		abandonEntrySlotWaiters() {
			this.#$23 = null;
			for (const waiter of this.#$24.splice(0)) waiter.resolve();
		}
		beginEntry(taskID) {
			if (this.#$21 !== null) throw new Error(`task [${taskID}] cannot enter component [${this.#$15}] while task [${this.#$21}] is entering`);
			if (this.#$23 === taskID) this.#$23 = null;
			this.#$21 = taskID;
		}
		endEntry(taskID) {
			if (this.#$21 !== taskID) return false;
			this.#$21 = null;
			this.#handOffEntrySlot();
			return true;
		}
		abandonLockWaiters() {
			const waiters = this.#$50.splice(0);
			for (const waiter of waiters) waiter.resolve();
		}
		cancelExclusiveLockWaiter(taskID) {
			const idx = this.#$50.findIndex((waiter) => waiter.taskID === taskID);
			if (idx === -1) return false;
			const [waiter] = this.#$50.splice(idx, 1);
			waiter.resolve();
			return true;
		}
		exclusiveRelease(taskID) {
			if (this.#$4f !== taskID) return false;
			this.#$4f = null;
			const handlers = this.#$57;
			if (handlers?.callbacks.length) {
				while (handlers.next < handlers.callbacks.length) {
					const index = handlers.next++;
					const fn = handlers.callbacks[index];
					handlers.callbacks[index] = void 0;
					try {
						fn();
					} catch (err) {
						throw err;
					}
				}
				handlers.callbacks.length = 0;
				handlers.next = 0;
			}
			this.#scheduleLockHandoff();
			return true;
		}
		#scheduleLockHandoff() {
			if (this.#$4e || this.#$50.length === 0) return;
			this.#$4e = true;
			queueMicrotask(() => {
				this.#$4e = false;
				if (this.#$4f !== null) return;
				const next = this.#$50.shift();
				if (!next) return;
				this.#$4f = next.taskID;
				next.resolve();
			});
		}
		onNextExclusiveRelease(fn) {
			(this.#$57 ??= {
				callbacks: [],
				next: 0
			}).callbacks.push(fn);
		}
		async waitForExclusiveRelease() {
			while (this.isExclusivelyLocked()) await new Promise((resolve) => this.onNextExclusiveRelease(resolve));
		}
		#getSuspendedTaskMeta(taskID) {
			const metas = [...this.#$8b.values()].filter((meta) => meta.thread.taskID() === taskID);
			return metas.find((meta) => meta.cancellable && this.suspendedThreadReady(meta.thread)) ?? metas[0];
		}
		suspendTask(args) {
			const { task, ...opts } = args;
			task.endInitialInvocationOnBlock();
			return this.suspendThread({
				thread: task.defaultThread(),
				...opts
			});
		}
		resumeTaskByID(taskID) {
			const meta = this.#getSuspendedTaskMeta(taskID);
			return meta ? this.resumeThread(meta.thread) : false;
		}
		suspendedTaskReady(taskID) {
			const meta = this.#getSuspendedTaskMeta(taskID);
			return meta ? this.suspendedThreadReady(meta.thread) : false;
		}
		suspendedTaskCancellable(taskID) {
			return !!this.#getSuspendedTaskMeta(taskID)?.cancellable;
		}
		isTaskSuspended(taskID) {
			return !!this.#getSuspendedTaskMeta(taskID);
		}
		*suspendedTaskMetas() {
			for (const meta of this.#$8b.values()) yield {
				...meta,
				task: meta.thread.task()
			};
		}
		noteUnresolvedExit(task) {
			this.#$96.add(task);
			$cm$checkForDeadlock(this.#$16.deadlock);
		}
		*unresolvedExitedTasks() {
			for (const task of this.#$96) {
				const root = task.getRootTask();
				if (root.isResolvedState() || root.isRejected()) this.#$96.delete(task);
				else yield task;
			}
		}
		#removeSuspendedThreadMeta(thread) {
			const meta = this.#$8b.get(thread);
			this.#$8b.delete(thread);
			return meta;
		}
		suspendThread(args) {
			const { thread, readyFn, cancellable, onResume, suspended = false, switching = false } = args;
			if (thread.componentIdx() !== this.#$15) throw new Error("assert: thread component idx should match async state");
			if (this.#$8b.has(thread)) throw new Error(`thread [${thread.id()}] already suspended`);
			let promise;
			let resume;
			if (onResume) resume = () => onResume(!thread.isCancelled() && !thread.isRejected() && !this.isTrapped());
			else {
				const resolvers = $cm$promiseWithResolvers();
				promise = resolvers.promise;
				resume = () => resolvers.resolve(!thread.isCancelled() && !thread.isRejected() && !this.isTrapped());
			}
			if (this.#$16.storeTrap.stopped) {
				this.markTrapped(this.#$16.storeTrap.error);
				resume();
				return promise;
			}
			this.#$8b.set(thread, {
				thread,
				cancellable,
				readyFn,
				resume,
				suspended
			});
			thread.notifyProgress();
			this.runTickLoop();
			$cm$checkForDeadlock(this.#$16.deadlock);
			if (!switching) this.checkSyncCallBlocked();
			return promise;
		}
		resumeThread(thread) {
			const meta = this.#removeSuspendedThreadMeta(thread);
			if (!meta) return false;
			meta.resume();
			return true;
		}
		markThreadReady(thread) {
			const meta = this.#$8b.get(thread);
			if (!meta || !meta.suspended) return false;
			meta.suspended = false;
			meta.readyFn = () => true;
			this.runTickLoop();
			return true;
		}
		isThreadSuspended(thread) {
			return this.#$8b.get(thread)?.suspended ?? false;
		}
		isThreadReady(thread) {
			const meta = this.#$8b.get(thread);
			return !!meta && !meta.suspended && this.suspendedThreadReady(thread);
		}
		suspendedThreadReady(thread) {
			const meta = this.#$8b.get(thread);
			if (!meta) return false;
			if (!meta.readyFn) throw new Error(`suspended thread [${thread.id()}] is missing a readiness function`);
			if (this.isTrapped() || meta.thread.isRejected()) return true;
			if (!meta.readyFn()) return false;
			if (!meta.thread.isImplicit()) return true;
			const task = meta.thread.task();
			return !task.needsExclusiveLock() || !this.isExclusivelyLocked() || this.exclusivelyLockedBy(task.id());
		}
		addPendingTaskStart() {
			this.#$62++;
		}
		removePendingTaskStart() {
			this.#$62--;
		}
		hasPendingSchedulerWork() {
			if (this.#$62 > 0) return true;
			if (this.#$4e) return true;
			if (this.#$8b.size === 0 || this.#heldBySyncCall()) return false;
			for (const meta of this.#$8b.values()) if (this.suspendedThreadReady(meta.thread)) return true;
			return false;
		}
		hasSyncCallCandidate() {
			for (const thread of this.#$8b.keys()) {
				if (!thread.hasIndex()) continue;
				if (this.suspendedThreadReady(thread)) return true;
			}
			return false;
		}
		hasRunningStackWithin(call) {
			if (this.#$62 > 0 || this.#$4e) return true;
			const data = this.threads.data();
			for (let i = 2; i < data.length; i += 2) {
				const thread = data[i];
				if (thread === null || typeof thread !== "object") continue;
				if (this.#$8b.has(thread) || !$cm$isWithinSyncCall(thread.task(), call)) continue;
				const callee = thread.awaitedCallee();
				if (callee !== null && !this.#calleeLetsCallerRun(callee)) continue;
				return true;
			}
			return false;
		}
		#calleeLetsCallerRun(callee) {
			if (callee.isResolvedState() || callee.isRejected()) return true;
			if (callee.hasEntered()) return false;
			for (const state of this.#$16.deadlock.asyncState.values()) if (state.componentIdx() === callee.componentIdx()) return !state.isTaskSuspended(callee.id());
			return true;
		}
		checkSyncCallBlocked() {
			return $cm$checkSyncCallBlocked(this.#$16.deadlock);
		}
		beginSyncCall(task) {
			this.#$16.deadlock.storeAsyncState.syncCalls.push({
				componentIdx: this.#$15,
				task
			});
		}
		endSyncCall(task) {
			const storeAsyncState = this.#$16.deadlock.storeAsyncState;
			const syncCalls = storeAsyncState.syncCalls;
			if (syncCalls.length === 1 && syncCalls[0].task === task) syncCalls.pop();
			else {
				const idx = syncCalls.findIndex((call) => call.task === task);
				if (idx === -1) return;
				syncCalls.splice(idx, 1);
			}
			const top = syncCalls.at(-1);
			const held = storeAsyncState.heldResumptions;
			for (let i = 0; i < held.length;) {
				const { task: heldTask, resume } = held[i];
				if (top !== void 0 && !$cm$isWithinSyncCall(heldTask, top)) {
					i++;
					continue;
				}
				held.splice(i, 1);
				resume();
			}
			for (const state of this.#$16.deadlock.asyncState.values()) if (state.hasPendingSchedulerWork()) state.runTickLoop();
		}
		resumeWhenNotHeld(task, resume) {
			const storeAsyncState = this.#$16.deadlock.storeAsyncState;
			const call = storeAsyncState.syncCalls.at(-1);
			if (call === void 0 || task === null || task === void 0 || $cm$isWithinSyncCall(task, call)) {
				resume();
				return;
			}
			storeAsyncState.heldResumptions.push({
				task,
				resume
			});
		}
		#heldBySyncCall() {
			const top = this.#$16.deadlock.storeAsyncState.syncCalls.at(-1);
			return top !== void 0 && top.componentIdx !== this.#$15;
		}
		stop() {
			this.#$92?.();
			this.#$92 = null;
			this.abandonLockWaiters();
			this.abandonEntrySlotWaiters();
			const held = this.#$16.deadlock.storeAsyncState.heldResumptions;
			for (let i = 0; i < held.length;) {
				if (held[i].task.componentIdx() !== this.#$15) {
					i++;
					continue;
				}
				const [{ resume }] = held.splice(i, 1);
				resume();
			}
			for (const thread of [...this.#$8b.keys()]) this.resumeThread(thread);
		}
		runTickLoop() {
			if (this.#$16.storeTrap.stopped || this.#$92 !== null) return;
			const run = () => {
				if (this.#$16.storeTrap.stopped) {
					this.#$92 = null;
					return;
				}
				const result = this.tick();
				if (this.#$16.storeTrap.stopped || result === $cm$TICK_DONE) {
					this.#$92 = null;
					return;
				}
				if (result === $cm$TICK_IDLE) $cm$checkForDeadlock(this.#$16.deadlock);
				this.#$92 = result === $cm$TICK_RESUMED ? $cm$onNextMacrotask(run) : $cm$afterDelay(run, $cm$IDLE_POLL_MS);
			};
			this.#$92 = $cm$onNextMacrotask(run);
		}
		tick() {
			const held = this.#heldBySyncCall();
			for (const [thread, meta] of this.#$8b) {
				if (!meta || !meta.readyFn) throw new Error(`missing/invalid thread meta despite thread [${thread.id()}] being present`);
				if (this.isTrapped() || meta.thread.isRejected()) {
					this.resumeThread(thread);
					return $cm$TICK_RESUMED;
				}
				if (held || !this.suspendedThreadReady(thread)) continue;
				this.resumeThread(thread);
				return $cm$TICK_RESUMED;
			}
			return this.#$8b.size > 0 ? $cm$TICK_IDLE : $cm$TICK_DONE;
		}
		createWaitable(args) {
			const Waitable = this.#$16.Waitable;
			if (!Waitable) throw new TypeError("this component state does not support waitables");
			return new Waitable({ target: args?.target });
		}
	};
}
let $cm$sharedComponentAsyncState;
function $cm$initializeComponentAsyncStateClass(context) {
	const ComponentAsyncState = $cm$sharedComponentAsyncState ??= $cm$defineComponentAsyncState();
	class ContextComponentAsyncState extends ComponentAsyncState {
		constructor(options) {
			super(context, options);
		}
	}
	return $cm$withConstructorStatics(ContextComponentAsyncState, {
		EVENT_HANDLER_EVENTS: {
			value: [...ComponentAsyncState.EVENT_HANDLER_EVENTS],
			enumerable: true
		},
		TickResult: {
			value: { ...ComponentAsyncState.TickResult },
			enumerable: true
		}
	});
}
const $cm$postReturnTrap = (context, componentIdx, error) => {
	let trap;
	if (error instanceof context.RuntimeError) trap = error;
	else {
		const message = /call stack|stack overflow|too much recursion/i.test(error?.message ?? "") ? context.stackOverflow : context.uncaughtException;
		trap = new context.RuntimeError(message, { cause: error });
	}
	$cm$getOrCreateAsyncState(context.lookup, componentIdx).markTrapped(trap);
	return trap;
};
const $cm$RESOURCE_TABLE_OWN = 2 ** 32;
const $cm$MAX_HANDLE_INDEX = 2 ** 28 - 1;
const $cm$tableGet = (context, table, handle) => {
	const scope = table[handle * 2];
	const value = $cm$checkedEntryValue(context, table, handle, scope);
	const own = value >= $cm$RESOURCE_TABLE_OWN;
	return {
		rep: own ? value - $cm$RESOURCE_TABLE_OWN : value,
		scope,
		own
	};
};
const $cm$tableFlag = $cm$RESOURCE_TABLE_FLAG;
const $cm$tableOwn = $cm$RESOURCE_TABLE_OWN;
const $cm$getHandleIndexSpace = (spaces, key) => {
	let space = spaces.get(key);
	if (space === void 0) {
		space = {
			next: 1,
			free: [],
			alloc() {
				if (this.free.length > 0) return this.free.pop();
				if (this.next > $cm$MAX_HANDLE_INDEX) throw new WebAssembly.RuntimeError("handle table full");
				return this.next++;
			},
			release(index) {
				this.free.push(index);
			}
		};
		spaces.set(key, space);
	}
	return space;
};
const $cm$tableCreateOwn = (spaces, table, rep, trackRep = true) => {
	rep >>>= 0;
	if (trackRep) table._createdReps.add(rep);
	const handle = $cm$getHandleIndexSpace(spaces, table._componentIdx ?? table).alloc();
	table[handle * 2] = 0;
	table[handle * 2 + 1] = rep + $cm$RESOURCE_TABLE_OWN;
	return handle;
};
const $cm$tableRemove = (context, table, handle, requireOwn = false) => {
	const scope = table[handle * 2];
	const value = $cm$checkedEntryValue(context, table, handle, scope);
	const own = value >= $cm$RESOURCE_TABLE_OWN;
	const rep = own ? value - $cm$RESOURCE_TABLE_OWN : value;
	if (requireOwn && !own) throw new context.RuntimeError("cannot lift a borrow handle as own");
	if (own && scope !== 0) throw new context.RuntimeError("cannot remove owned resource while borrowed");
	const borrowTask = own ? void 0 : context.scopeTasks.get(scope);
	table[handle * 2] = $cm$RESOURCE_TABLE_FLAG;
	table[handle * 2 + 1] = 0;
	$cm$getHandleIndexSpace(context.indexSpaces, table._componentIdx ?? table).release(handle);
	borrowTask?.removeBorrowedHandle();
	return {
		rep,
		scope,
		own
	};
};
const $cm$isInt8 = (value) => typeof value === "number" && value === value << 24 >> 24;
const $cm$isUint8 = (value) => typeof value === "number" && value === (value & 255);
const $cm$isInt16 = (value) => typeof value === "number" && value === value << 16 >> 16;
const $cm$isUint16 = (value) => typeof value === "number" && value === (value & 65535);
const $cm$isInt32 = (value) => typeof value === "number" && value === value >> 0;
const $cm$isUint32 = (value) => typeof value === "number" && value === value >>> 0;
const $cm$isInt64 = (value) => typeof value === "bigint" && value === BigInt.asIntN(64, value);
const $cm$isUint64 = (value) => typeof value === "bigint" && value === BigInt.asUintN(64, value);
function $cm$invalidNumericPrimitive(type, value) {
	throw new TypeError(`invalid ${type} value [${value}]`);
}
const $cm$toUint64 = (context, value) => {
	const converted = BigInt(value);
	if (context.strict && !$cm$isUint64(converted)) $cm$invalidNumericPrimitive("u64", converted);
	return BigInt.asUintN(64, converted);
};
const $cm$isValidNumericPrimitive = (type, value) => {
	switch (type) {
		case "bool": return value === 0 || value === 1;
		case "s8": return $cm$isInt8(value);
		case "u8": return $cm$isUint8(value);
		case "s16": return $cm$isInt16(value);
		case "u16": return $cm$isUint16(value);
		case "s32": return $cm$isInt32(value);
		case "u32": return $cm$isUint32(value);
		case "s64": return $cm$isInt64(value);
		case "u64": return $cm$isUint64(value);
		case "f32":
		case "f64": return typeof value === "number";
		default: return false;
	}
};
const $cm$requireValidNumericPrimitive = (type, value) => {
	if (!$cm$isValidNumericPrimitive(type, value)) $cm$invalidNumericPrimitive(type, value);
	return true;
};
const $cm$dataView = (context, memory) => context.view.buffer === memory.buffer ? context.view : context.view = new DataView(memory.buffer);
const $cm$nonAscii = /[^\x00-\x7f]/;
function $cm$requireString(value) {
	if (typeof value !== "string") throw new TypeError("expected a string, received [" + typeof value + "]");
	return value;
}
function $cm$utf8Size(s) {
	if (s.length >= 256 && !$cm$nonAscii.test(s)) return s.length;
	let len = 0;
	for (let i = 0; i < s.length; i++) {
		const ch = s.charCodeAt(i);
		if (ch < 128) len += 1;
		else if (ch < 2048) len += 2;
		else if (ch >= 55296 && ch <= 56319 && i + 1 < s.length && (s.charCodeAt(i + 1) & 64512) === 56320) {
			len += 4;
			i++;
		} else len += 3;
	}
	return len;
}
function $cm$writeUtf8(encoder, s, ptr, len, memory, shortAscii = false) {
	const out = new Uint8Array(memory.buffer, ptr, len);
	if (shortAscii && len <= 32 && len === s.length) {
		for (let i = 0; i < len; i++) out[i] = s.charCodeAt(i);
		return {
			ptr,
			len
		};
	}
	const { read, written } = encoder.encodeInto(s, out);
	if (read !== s.length || written !== len) $cm$finishUtf8(s, read, out, written);
	return {
		ptr,
		len
	};
}
function $cm$finishUtf8(s, read, out, written) {
	const failure = "failed to encode whole string";
	if (read >>> 0 !== read || read > s.length || written >>> 0 !== written || written > out.length) throw new Error(failure);
	if (read > 0 && (s.charCodeAt(read - 1) & 64512) === 55296 && (s.charCodeAt(read) & 64512) === 56320) throw new Error(failure);
	for (let i = read; i < s.length; i++) {
		let scalar = s.charCodeAt(i);
		let size = 3;
		if (scalar < 128) size = 1;
		else if (scalar < 2048) size = 2;
		else if ((scalar & 63488) === 55296) {
			const next = s.charCodeAt(i + 1);
			if (scalar < 56320 && (next & 64512) === 56320) {
				scalar = 65536 + (scalar - 55296 << 10) + (next - 56320);
				size = 4;
				i++;
			} else scalar = 65533;
		}
		if (written + size > out.length) throw new Error(failure);
		if (size === 1) {
			out[written++] = scalar;
			continue;
		}
		if (size === 2) out[written++] = 192 | scalar >> 6;
		else if (size === 3) out[written++] = 224 | scalar >> 12;
		else {
			out[written++] = 240 | scalar >> 18;
			out[written++] = 128 | scalar >> 12 & 63;
		}
		if (size > 2) out[written++] = 128 | scalar >> 6 & 63;
		out[written++] = 128 | scalar & 63;
	}
	if (written !== out.length) throw new Error(failure);
}
const $cm$utf8Encode = (encoder, value, realloc, memory, shortAscii = false) => {
	const s = $cm$requireString(value);
	if (s.length === 0) return {
		ptr: 1,
		len: 0
	};
	const len = $cm$utf8Size(s);
	return $cm$writeUtf8(encoder, s, realloc(0, 0, 1, len), len, memory, shortAscii);
};
const $cm$MAX_LENGTH = 2 ** 28 - 1;
function $cm$defineRepTable() {
	return class RepTable {
		#$16;
		#$87;
		#$18 = [0, null];
		#$7f = 0;
		target;
		#$82 = null;
		constructor(context, store, args) {
			this.#$16 = context;
			this.#$87 = store;
			this.target = args?.target;
			this.#$82 = args?.space ?? null;
		}
		data() {
			return this.#$18;
		}
		#slot(rep) {
			if (!Number.isInteger(rep) || rep <= 0 || rep > $cm$MAX_LENGTH) return -1;
			const idx = rep * 2;
			return idx < this.#$18.length ? idx : -1;
		}
		insert(val) {
			if (this.#$82 !== null) {
				const rep = this.#$82.alloc();
				this.#$18[rep * 2] = val;
				this.#$18[rep * 2 + 1] = null;
				this.#$7f += 1;
				return rep;
			}
			const freeIdx = this.#$18[0];
			if (freeIdx === 0) {
				const rep = this.#$18.length >> 1;
				if (rep > $cm$MAX_LENGTH) throw new this.#$16.RuntimeError("handle table full");
				this.#$18.push(val);
				this.#$18.push(null);
				this.#$7f += 1;
				return rep;
			}
			const placementIdx = freeIdx * 2;
			SAFETY: if (this.#$18[placementIdx] !== this.#$87.free) throw new Error("corrupt rep table freelist: head does not point at a freed slot");
			this.#$18[0] = this.#$18[placementIdx + 1];
			this.#$18[placementIdx] = val;
			this.#$18[placementIdx + 1] = null;
			this.#$7f += 1;
			return freeIdx;
		}
		get(rep) {
			if (rep === 0) throw new this.#$16.RuntimeError("invalid resource rep during get, (cannot be 0)");
			const baseIdx = this.#slot(rep);
			if (baseIdx < 0) return;
			const val = this.#$18[baseIdx];
			if (val === this.#$87.free) return;
			return val;
		}
		contains(rep) {
			if (rep === 0) throw new this.#$16.RuntimeError("invalid resource rep during contains, (cannot be 0)");
			const baseIdx = this.#slot(rep);
			if (baseIdx < 0) return false;
			const val = this.#$18[baseIdx];
			return val !== this.#$87.free && !!val;
		}
		remove(rep) {
			if (rep === 0) throw new this.#$16.RuntimeError("invalid resource rep during remove, (cannot be 0)");
			const baseIdx = this.#slot(rep);
			if (baseIdx < 0) throw new this.#$16.RuntimeError(`unknown handle index ${rep >>> 0}`);
			if (this.#$82 !== null) {
				const val = this.#$18[baseIdx];
				if (val === void 0 || val === this.#$87.free) throw new this.#$16.RuntimeError(`unknown handle index ${rep >>> 0}`);
				this.#$18[baseIdx] = this.#$87.free;
				this.#$18[baseIdx + 1] = null;
				this.#$7f -= 1;
				this.#$82.release(rep);
				return val;
			}
			const val = this.#$18[baseIdx];
			if (val === this.#$87.free) throw new this.#$16.RuntimeError(`double removal of rep [${rep >>> 0}] (already freed)`);
			this.#$18[baseIdx] = this.#$87.free;
			this.#$18[baseIdx + 1] = this.#$18[0];
			this.#$18[0] = rep;
			this.#$7f -= 1;
			return val;
		}
		size() {
			return this.#$7f;
		}
		clear() {
			if (this.#$82) {
				for (let rep = 1; rep < this.#$18.length / 2; rep++) if (this.#$18[rep * 2 + 1] === null && this.#$18[rep * 2] !== this.#$87.free) this.#$82.release(rep);
			}
			this.#$7f = 0;
			this.#$18 = [0, null];
		}
	};
}
let $cm$sharedRepTable;
function $cm$initializeRepTableClass(context) {
	const RepTable = $cm$sharedRepTable ??= $cm$defineRepTable();
	const store = { free: Symbol("RepTable.free") };
	class ContextRepTable extends RepTable {
		constructor(options) {
			super(context, store, options);
		}
	}
	return $cm$withConstructorStatics(ContextRepTable, { FREE: {
		value: store.free,
		enumerable: true
	} });
}
const $cm$initializeRuntimeErrorConstructor = (platform) => platform.RuntimeError;
const $cm$initializeComponentErrorClass = () => {
	class ComponentError extends Error {
		constructor(value) {
			const enumerable = typeof value !== "string";
			super(enumerable ? `${String(value)} (see error.payload)` : value);
			Object.defineProperty(this, "payload", {
				value,
				enumerable
			});
		}
	}
	return ComponentError;
};
const $cm$initializeFileCompileCache = (nodejsCompat) => {
	return {
		node: !!(nodejsCompat && globalThis.process?.versions?.node),
		fs: void 0
	};
};
const $cm$base64Compile = (context, encoded) => {
	const bytes = typeof Uint8Array.fromBase64 === "function" ? Uint8Array.fromBase64(encoded) : Uint8Array.from(atob(encoded), (byte) => byte.charCodeAt(0));
	return context.WebAssembly.compile(bytes);
};
const $cm$fetchCompile = async (context, url) => {
	if (url.protocol === "file:" && context.nodejsCompat && context.fileCache.node) {
		const moduleUrl = new URL("node:fs/promises");
		context.fileCache.fs ??= await import(moduleUrl.href);
		return context.WebAssembly.compile(await context.fileCache.fs.readFile(url));
	}
	return fetch(url).then(context.WebAssembly.compileStreaming);
};
const $cm$instantiateCore = (platform, module, imports) => platform.instantiate(module, imports);
const $cm$getErrorPayload = (hasOwnProperty, error) => {
	if (error && hasOwnProperty.call(error, "payload")) return error.payload;
	if (error instanceof Error) throw error;
	return error;
};
function $cm$defineWaitable() {
	return class Waitable {
		#$15;
		#$60 = null;
		#$67;
		#$71;
		#$6b;
		#$99 = null;
		#$33 = false;
		#idx = null;
		target;
		constructor(args) {
			const { componentIdx } = args;
			this.#$15 = componentIdx;
			this.target = args.target;
			this.#resetPromise();
		}
		componentIdx() {
			return this.#$15;
		}
		isInSet() {
			return this.#$99 !== null;
		}
		hasSyncWaiter() {
			return this.#$33;
		}
		setSyncWaiter(value) {
			this.#$33 = value;
		}
		idx() {
			return this.#idx;
		}
		setIdx(idx) {
			if (idx === 0) throw new Error("waitable idx cannot be zero");
			this.#idx = idx;
		}
		setTarget(tgt) {
			this.target = tgt;
		}
		#resetPromise() {
			const { promise, resolve, reject } = $cm$promiseWithResolvers();
			this.#$67 = promise;
			this.#$71 = resolve;
			this.#$6b = reject;
		}
		resolve() {
			this.#$71();
		}
		reject(err) {
			this.#$6b(err);
		}
		promise() {
			return this.#$67;
		}
		hasPendingEvent() {
			return this.#$60 !== null;
		}
		setPendingEvent(fn) {
			this.#$60 = fn;
		}
		getPendingEvent() {
			if (this.#$60 === null) return null;
			const eventFn = this.#$60;
			this.#$60 = null;
			const e = eventFn();
			this.#resetPromise();
			return e;
		}
		join(waitableSet) {
			if (waitableSet === void 0) throw new TypeError("waitable set must be not be undefined");
			if (this.#$99) this.#$99.removeWaitable(this);
			this.#$99 = waitableSet;
			if (waitableSet) waitableSet.addWaitable(this);
		}
		drop() {
			this.join(null);
		}
		async waitForPendingEvent(args) {
			const { cstate } = args;
			if (!cstate) throw new TypeError("missing component state");
			if (this.#$99 !== null || this.#$33) throw new Error("waitable is already in a set/has a sync waiter");
			this.#$33 = true;
			try {
				await cstate.waitUntil({
					cancellable: false,
					readyFn: () => this.hasPendingEvent()
				});
			} finally {
				this.#$33 = false;
			}
		}
	};
}
let $cm$sharedWaitable;
function $cm$initializeWaitableClass() {
	const Waitable = $cm$sharedWaitable ??= $cm$defineWaitable();
	return class StoreWaitable extends Waitable {};
}
const $cm$SLOT_COUNT = 2;
function $cm$loadSlots(globals, next) {
	const previous = globals.storage;
	if (previous === next) return;
	for (let slot = 0; slot < $cm$SLOT_COUNT; slot++) {
		if (previous !== void 0) previous[slot] = globals.slots[slot].value;
		if (next !== void 0) globals.slots[slot].value = next[slot];
	}
	globals.storage = next;
	globals.loaded.value = next === void 0 ? 0 : 1;
}
function $cm$guardCannotLeave(context, componentIdx, fn, freshContextSlots = false) {
	const { registers } = context;
	return (...args) => {
		const state = $cm$getOrCreateAsyncState(context.lookup, componentIdx);
		const previousMayLeave = state.mayLeave;
		state.mayLeave = false;
		if (freshContextSlots) {
			const slots = [0, 0];
			registers.freshContextSlots = slots;
			const globals = registers.contextSlots?.components.find((other) => other.componentIdx === componentIdx);
			if (globals !== void 0) $cm$loadSlots(globals, slots);
		}
		try {
			return fn(...args);
		} finally {
			if (freshContextSlots) registers.freshContextSlots = void 0;
			state.mayLeave = previousMayLeave;
		}
	};
}
const $cm$initializeStreams = (RepTable) => new RepTable({ target: "global stream map" });
const $cm$initializeFutures = (RepTable) => new RepTable({ target: "global future map" });
const $cm$decodeUtf8 = (RuntimeError, decoder, input, shortAscii = false) => {
	ascii: if (shortAscii && input instanceof Uint8Array && input.length > 0 && input.length <= 32) {
		const length = input.length;
		if (length === 2) {
			const a = input[0], b = input[1];
			if ((a | b) >= 128) break ascii;
			return String.fromCharCode(a, b);
		}
		let text = "";
		let i = 0;
		for (; i + 4 <= length; i += 4) {
			const a = input[i], b = input[i + 1], c = input[i + 2], d = input[i + 3];
			if ((a | b | c | d) >= 128) break ascii;
			text += String.fromCharCode(a, b, c, d);
		}
		for (; i < length; i++) {
			const byte = input[i];
			if (byte >= 128) break ascii;
			text += String.fromCharCode(byte);
		}
		return text;
	}
	try {
		return decoder.decode(input);
	} catch (error) {
		if (!(error instanceof TypeError)) throw error;
		let bytes;
		try {
			bytes = ArrayBuffer.isView(input) ? new Uint8Array(input.buffer, input.byteOffset, input.byteLength) : new Uint8Array(input);
		} catch {
			throw error;
		}
		for (let i = 0; i < bytes.length; i++) {
			const lead = bytes[i];
			if (lead < 128) continue;
			const count = lead >= 194 && lead <= 223 ? 1 : lead >= 224 && lead <= 239 ? 2 : lead >= 240 && lead <= 244 ? 3 : -1;
			if (count < 0) throw new RuntimeError("invalid utf-8");
			for (let j = 1; j <= count; j++) {
				if (i + j >= bytes.length) throw new RuntimeError("incomplete utf-8 byte sequence");
				const byte = bytes[i + j];
				if (byte < 128 || byte > 191 || j === 1 && (lead === 224 && byte < 160 || lead === 237 && byte > 159 || lead === 240 && byte < 144 || lead === 244 && byte > 143)) throw new RuntimeError("invalid utf-8");
			}
			i += count;
		}
		throw error;
	}
};
const guardCannotLeave = $cm$guardCannotLeave;
const _checkIdle = $cm$checkIdle;
const _checkMayLeave = $cm$checkMayLeave;
const getOrCreateAsyncState = $cm$getOrCreateAsyncState;
const _guardMayLeave = $cm$guardMayLeave;
const _guardTrap = $cm$guardTrap;
const _jcoInitializeComponentAsyncStateClass = $cm$initializeComponentAsyncStateClass;
const _jcoInitializeCoreTrapMessages = $cm$initializeCoreTrapMessages;
const _jcoInitializeStoreTrap = $cm$initializeStoreTrap;
const _postReturnTrap = $cm$postReturnTrap;
const _recordTrap = $cm$recordTrap;
const _reportTrap = $cm$reportTrap;
const _stopInstance = $cm$stopInstance;
const _trackHostOperation = $cm$trackHostOperation;
const _whenIdle = $cm$whenIdle;
const _requireValidNumericPrimitive = $cm$requireValidNumericPrimitive;
const toUint64 = $cm$toUint64;
const base64Compile = $cm$base64Compile;
const fetchCompile = $cm$fetchCompile;
const getErrorPayload = $cm$getErrorPayload;
const _jcoInitializeComponentErrorClass = $cm$initializeComponentErrorClass;
const _jcoInitializeFileCompileCache = $cm$initializeFileCompileCache;
const _jcoInitializeRepTableClass = $cm$initializeRepTableClass;
const _jcoInitializeRuntimeErrorConstructor = $cm$initializeRuntimeErrorConstructor;
const instantiateCore = $cm$instantiateCore;
const _jcoInitializeFutures = $cm$initializeFutures;
const dataView = $cm$dataView;
const _decodeUtf8 = $cm$decodeUtf8;
const rscTableCreateOwn = $cm$tableCreateOwn;
const T_FLAG = $cm$tableFlag;
const rscTableGet = $cm$tableGet;
const rscTableRemove = $cm$tableRemove;
const _jcoInitializeStreams = $cm$initializeStreams;
const _utf8AllocateAndEncode = $cm$utf8Encode;
const _jcoInitializeWaitableClass = $cm$initializeWaitableClass;
import { environment, exit as exit$1, stderr, stdin, stdout, terminalInput, terminalOutput, terminalStderr, terminalStdin, terminalStdout } from "@bytecodealliance/preview2-shim/cli";
import { monotonicClock } from "@bytecodealliance/preview2-shim/clocks";
import { error, poll as poll$1, streams } from "@bytecodealliance/preview2-shim/io";
import { insecureSeed as insecureSeed$1 } from "@bytecodealliance/preview2-shim/random";
const { getEnvironment } = environment;
if (getEnvironment === void 0) {
	const err = new Error("unexpectedly undefined local import 'getEnvironment', was 'getEnvironment' available at instantiation?");
	console.error("ERROR:", err.toString());
	throw err;
}
const { exit } = exit$1;
if (exit === void 0) {
	const err = new Error("unexpectedly undefined local import 'exit', was 'exit' available at instantiation?");
	console.error("ERROR:", err.toString());
	throw err;
}
const { getStderr } = stderr;
if (getStderr === void 0) {
	const err = new Error("unexpectedly undefined local import 'getStderr', was 'getStderr' available at instantiation?");
	console.error("ERROR:", err.toString());
	throw err;
}
const { getStdin } = stdin;
if (getStdin === void 0) {
	const err = new Error("unexpectedly undefined local import 'getStdin', was 'getStdin' available at instantiation?");
	console.error("ERROR:", err.toString());
	throw err;
}
const { getStdout } = stdout;
if (getStdout === void 0) {
	const err = new Error("unexpectedly undefined local import 'getStdout', was 'getStdout' available at instantiation?");
	console.error("ERROR:", err.toString());
	throw err;
}
const { TerminalInput } = terminalInput;
if (TerminalInput === void 0) {
	const err = new Error("unexpectedly undefined local import 'TerminalInput', was 'TerminalInput' available at instantiation?");
	console.error("ERROR:", err.toString());
	throw err;
}
const { TerminalOutput } = terminalOutput;
if (TerminalOutput === void 0) {
	const err = new Error("unexpectedly undefined local import 'TerminalOutput', was 'TerminalOutput' available at instantiation?");
	console.error("ERROR:", err.toString());
	throw err;
}
const { getTerminalStderr } = terminalStderr;
if (getTerminalStderr === void 0) {
	const err = new Error("unexpectedly undefined local import 'getTerminalStderr', was 'getTerminalStderr' available at instantiation?");
	console.error("ERROR:", err.toString());
	throw err;
}
const { getTerminalStdin } = terminalStdin;
if (getTerminalStdin === void 0) {
	const err = new Error("unexpectedly undefined local import 'getTerminalStdin', was 'getTerminalStdin' available at instantiation?");
	console.error("ERROR:", err.toString());
	throw err;
}
const { getTerminalStdout } = terminalStdout;
if (getTerminalStdout === void 0) {
	const err = new Error("unexpectedly undefined local import 'getTerminalStdout', was 'getTerminalStdout' available at instantiation?");
	console.error("ERROR:", err.toString());
	throw err;
}
const { subscribeDuration } = monotonicClock;
if (subscribeDuration === void 0) {
	const err = new Error("unexpectedly undefined local import 'subscribeDuration', was 'subscribeDuration' available at instantiation?");
	console.error("ERROR:", err.toString());
	throw err;
}
const { Error: Error$1 } = error;
if (Error$1 === void 0) {
	const err = new Error("unexpectedly undefined local import 'Error$1', was 'Error' available at instantiation?");
	console.error("ERROR:", err.toString());
	throw err;
}
const { Pollable, poll } = poll$1;
if (Pollable === void 0) {
	const err = new Error("unexpectedly undefined local import 'Pollable', was 'Pollable' available at instantiation?");
	console.error("ERROR:", err.toString());
	throw err;
}
if (poll === void 0) {
	const err = new Error("unexpectedly undefined local import 'poll', was 'poll' available at instantiation?");
	console.error("ERROR:", err.toString());
	throw err;
}
const { InputStream, OutputStream } = streams;
if (InputStream === void 0) {
	const err = new Error("unexpectedly undefined local import 'InputStream', was 'InputStream' available at instantiation?");
	console.error("ERROR:", err.toString());
	throw err;
}
if (OutputStream === void 0) {
	const err = new Error("unexpectedly undefined local import 'OutputStream', was 'OutputStream' available at instantiation?");
	console.error("ERROR:", err.toString());
	throw err;
}
const { insecureSeed } = insecureSeed$1;
if (insecureSeed === void 0) {
	const err = new Error("unexpectedly undefined local import 'insecureSeed', was 'insecureSeed' available at instantiation?");
	console.error("ERROR:", err.toString());
	throw err;
}
const _jcoDataViewCacheContext = { view: new DataView(new ArrayBuffer(0)) };
const _jcoStrictNumericContext = { strict: false };
const TEXT_DECODER_UTF8 = new TextDecoder("utf-8", {
	fatal: true,
	ignoreBOM: true
});
const TEXT_ENCODER_UTF8 = new TextEncoder();
const HANDLE_INDEX_SPACES = new Map();
const _jcoResourceTableGetContext = { RuntimeError: WebAssembly.RuntimeError };
const RESOURCE_SCOPE_TASKS = new Map();
const _jcoResourceRemoveContext = {
	RuntimeError: WebAssembly.RuntimeError,
	indexSpaces: HANDLE_INDEX_SPACES,
	scopeTasks: RESOURCE_SCOPE_TASKS
};
const _jcoCurrentBorrowContext = { borrows: [] };
const ASYNC_STATE = new Map();
const Waitable = _jcoInitializeWaitableClass();
const RepTable = _jcoInitializeRepTableClass(_jcoResourceTableGetContext);
const INSTANCE_FLAGS = new Map();
const STORE_TRAP = _jcoInitializeStoreTrap();
const CORE_TRAP_MESSAGES = _jcoInitializeCoreTrapMessages({
	"unreachable": "wasm trap: wasm `unreachable` instruction executed",
	"memory access out of bounds": "wasm trap: out of bounds memory access",
	"divide by zero": "wasm trap: integer divide by zero",
	"remainder by zero": "wasm trap: integer divide by zero",
	"divide result unrepresentable": "wasm trap: integer overflow",
	"float unrepresentable in integer range": "wasm trap: invalid conversion to integer",
	"table index is out of bounds": "wasm trap: undefined element: out of bounds table access",
	"function signature mismatch": "wasm trap: indirect call type mismatch",
	"call stack exhausted": "wasm trap: call stack exhausted"
});
const _jcoComponentNormalizeTrapContext = {
	RuntimeError: WebAssembly.RuntimeError,
	messages: CORE_TRAP_MESSAGES
};
const STORE_ASYNC_STATE = {
	deadlockCheck: null,
	pendingHostOperations: 0,
	hostOperationsByComponent: null,
	hostWakeupScheduled: false,
	idleWaiters: new Set(),
	syncCalls: [],
	heldResumptions: []
};
const _jcoComponentDeadlockContext = {
	RuntimeError: WebAssembly.RuntimeError,
	storeTrap: STORE_TRAP,
	storeAsyncState: STORE_ASYNC_STATE,
	asyncState: ASYNC_STATE
};
const _jcoComponentStateLookupContext = {
	asyncState: ASYNC_STATE,
	ComponentAsyncState: _jcoInitializeComponentAsyncStateClass({
		RuntimeError: WebAssembly.RuntimeError,
		RepTable,
		indexSpaces: HANDLE_INDEX_SPACES,
		instanceFlags: INSTANCE_FLAGS,
		storeTrap: STORE_TRAP,
		normalization: _jcoComponentNormalizeTrapContext,
		cannotEnter: "wasm trap: cannot enter component instance",
		deadlock: _jcoComponentDeadlockContext,
		Waitable,
		reportTrap: (err) => _reportTrap(_jcoComponentReportTrapContext, err),
		checkIdle: () => _checkIdle(_jcoComponentIdleContext)
	})
};
const CURRENT_TASK_META = {};
const _jcoThreadLookupContext = {
	lookup: _jcoComponentStateLookupContext,
	registers: CURRENT_TASK_META
};
const WebAssemblyRuntimeError = _jcoInitializeRuntimeErrorConstructor(WebAssembly);
const ASYNC_TASKS_BY_COMPONENT_IDX = new Map();
const symbolDispose = Symbol.dispose || Symbol.for("dispose");
const STREAMS = _jcoInitializeStreams(RepTable);
const FUTURES = _jcoInitializeFutures(RepTable);
const _jcoComponentStopContext = {
	RuntimeError: WebAssembly.RuntimeError,
	storeTrap: STORE_TRAP,
	storeAsyncState: STORE_ASYNC_STATE,
	asyncState: ASYNC_STATE,
	tasks: ASYNC_TASKS_BY_COMPONENT_IDX,
	symbolDispose,
	RepTable,
	channels: [STREAMS, FUTURES]
};
const _jcoComponentIdleContext = {
	storeTrap: STORE_TRAP,
	storeAsyncState: STORE_ASYNC_STATE,
	tasks: ASYNC_TASKS_BY_COMPONENT_IDX
};
const _jcoComponentReportTrapContext = {
	RuntimeError: WebAssembly.RuntimeError,
	storeTrap: STORE_TRAP,
	normalization: _jcoComponentNormalizeTrapContext
};
const _jcoComponentHostOperationContext = {
	RuntimeError: WebAssembly.RuntimeError,
	storeTrap: STORE_TRAP,
	storeAsyncState: STORE_ASYNC_STATE,
	asyncState: ASYNC_STATE,
	symbolDispose
};
const _jcoComponentPostReturnTrapContext = {
	RuntimeError: WebAssembly.RuntimeError,
	lookup: _jcoComponentStateLookupContext,
	stackOverflow: "wasm trap: call stack exhausted",
	uncaughtException: "wasm trap: uncaught exception propagated out of component"
};
const _jcoComponentMayLeaveContext = {
	RuntimeError: WebAssembly.RuntimeError,
	instanceFlags: INSTANCE_FLAGS
};
const _jcoComponentRecordTrapContext = {
	RuntimeError: WebAssembly.RuntimeError,
	registers: CURRENT_TASK_META,
	lookup: _jcoComponentStateLookupContext
};
const _jcoBase64CompileContext = {
	WebAssembly,
	nodejsCompat: true
};
const _jcoFileCompileCache = _jcoInitializeFileCompileCache(true);
const _jcoFetchCompileContext = {
	WebAssembly,
	nodejsCompat: true,
	fileCache: _jcoFileCompileCache
};
const symbolCabiDispose = Symbol.for("cabiDispose");
const symbolRscHandle = Symbol("handle");
const symbolRscRep = Symbol.for("cabiRep");
const HANDLE_TABLES = [];
const ComponentError = _jcoInitializeComponentErrorClass();
const hasOwnProperty = Object.prototype.hasOwnProperty;
let _jcoSyncCallFailure = null;
let exports0;
const _trampoline6 = function(arg0) {
	try {
		_checkMayLeave(_jcoComponentMayLeaveContext, 0);
		let variant0;
		switch (arg0) {
			case 0:
				variant0 = {
					tag: "ok",
					val: void 0
				};
				break;
			case 1:
				variant0 = {
					tag: "err",
					val: void 0
				};
				break;
			default: throw new TypeError("invalid variant discriminant for expected");
		}
		try {
			_trackHostOperation(_jcoComponentHostOperationContext, () => exit(variant0));
		} catch (err) {
			if (!STORE_TRAP.stopped && _jcoSyncCallFailure === null) _jcoSyncCallFailure = { error: err };
			throw err;
		}
		getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).throwIfInterrupted();
		return;
	} catch (err) {
		throw _recordTrap(_jcoComponentRecordTrapContext, 0, err, false);
	}
};
_trampoline6.fnName = "wasi:cli/exit@0.2.12#exit";
const handleTable0 = [T_FLAG, 0];
handleTable0._createdReps = new Set();
handleTable0._componentIdx = 0;
handleTable0._resourceKind = "host-defined resource";
const captureTable0 = new Map();
let captureCnt0 = 0;
STORE_TRAP.resourceTables.push({
	handles: handleTable0,
	captures: captureTable0
});
HANDLE_TABLES[0] = handleTable0;
const _trampoline7 = function(arg0) {
	try {
		_checkMayLeave(_jcoComponentMayLeaveContext, 0);
		var handle1 = arg0;
		var rep2 = rscTableGet(_jcoResourceTableGetContext, handleTable0, handle1).rep;
		var rsc0 = captureTable0.get(rep2);
		if (!rsc0) {
			rsc0 = Object.create(Pollable.prototype);
			Object.defineProperty(rsc0, symbolRscHandle, {
				writable: true,
				value: handle1
			});
			Object.defineProperty(rsc0, symbolRscRep, {
				writable: true,
				value: rep2
			});
		}
		_jcoCurrentBorrowContext.borrows.push(rsc0);
		try {
			_trackHostOperation(_jcoComponentHostOperationContext, () => rsc0.block());
		} catch (err) {
			if (!STORE_TRAP.stopped && _jcoSyncCallFailure === null) _jcoSyncCallFailure = { error: err };
			throw err;
		}
		getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).throwIfInterrupted();
		for (const entry of _jcoCurrentBorrowContext.borrows) {
			const rsc = entry.rsc ?? entry;
			if (entry.drop) {
				if (rsc[symbolRscHandle]) entry.drop(rsc[symbolRscHandle]);
			}
			rsc[symbolRscHandle] = void 0;
		}
		_jcoCurrentBorrowContext.borrows = [];
		return;
	} catch (err) {
		throw _recordTrap(_jcoComponentRecordTrapContext, 0, err, false);
	}
};
_trampoline7.fnName = "wasi:io/poll@0.2.12#block";
const handleTable3 = [T_FLAG, 0];
handleTable3._createdReps = new Set();
handleTable3._componentIdx = 0;
handleTable3._resourceKind = "host-defined resource";
handleTable3._resourcePeers = handleTable0._resourcePeers ??= [handleTable0];
handleTable3._resourcePeers.push(handleTable3);
const captureTable3 = new Map();
let captureCnt3 = 0;
STORE_TRAP.resourceTables.push({
	handles: handleTable3,
	captures: captureTable3
});
HANDLE_TABLES[3] = handleTable3;
const _trampoline8 = function(arg0) {
	try {
		_checkMayLeave(_jcoComponentMayLeaveContext, 0);
		var handle1 = arg0;
		var rep2 = rscTableGet(_jcoResourceTableGetContext, handleTable3, handle1).rep;
		var rsc0 = captureTable3.get(rep2);
		if (!rsc0) {
			rsc0 = Object.create(OutputStream.prototype);
			Object.defineProperty(rsc0, symbolRscHandle, {
				writable: true,
				value: handle1
			});
			Object.defineProperty(rsc0, symbolRscRep, {
				writable: true,
				value: rep2
			});
		}
		_jcoCurrentBorrowContext.borrows.push(rsc0);
		let ret;
		try {
			ret = _trackHostOperation(_jcoComponentHostOperationContext, () => rsc0.subscribe());
		} catch (err) {
			if (!STORE_TRAP.stopped && _jcoSyncCallFailure === null) _jcoSyncCallFailure = { error: err };
			throw err;
		}
		getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).throwIfInterrupted();
		for (const entry of _jcoCurrentBorrowContext.borrows) {
			const rsc = entry.rsc ?? entry;
			if (entry.drop) {
				if (rsc[symbolRscHandle]) entry.drop(rsc[symbolRscHandle]);
			}
			rsc[symbolRscHandle] = void 0;
		}
		_jcoCurrentBorrowContext.borrows = [];
		if (!(ret instanceof Pollable)) throw new TypeError("Resource error: Not a valid \"Pollable\" resource.");
		var handle3 = ret[symbolRscHandle];
		if (!handle3) {
			const rep = (ret[symbolRscRep] ?? ++captureCnt0) >>> 0;
			captureTable0.set(rep, ret);
			handle3 = rscTableCreateOwn(HANDLE_INDEX_SPACES, handleTable0, rep);
		}
		return handle3;
	} catch (err) {
		throw _recordTrap(_jcoComponentRecordTrapContext, 0, err, false);
	}
};
_trampoline8.fnName = "wasi:io/streams@0.2.12#subscribe";
const handleTable2 = [T_FLAG, 0];
handleTable2._createdReps = new Set();
handleTable2._componentIdx = 0;
handleTable2._resourceKind = "host-defined resource";
handleTable2._resourcePeers = handleTable0._resourcePeers ??= [handleTable0];
handleTable2._resourcePeers.push(handleTable2);
const captureTable2 = new Map();
let captureCnt2 = 0;
STORE_TRAP.resourceTables.push({
	handles: handleTable2,
	captures: captureTable2
});
HANDLE_TABLES[2] = handleTable2;
const _trampoline9 = function() {
	try {
		_checkMayLeave(_jcoComponentMayLeaveContext, 0);
		let ret;
		try {
			ret = _trackHostOperation(_jcoComponentHostOperationContext, () => getStdin());
		} catch (err) {
			if (!STORE_TRAP.stopped && _jcoSyncCallFailure === null) _jcoSyncCallFailure = { error: err };
			throw err;
		}
		getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).throwIfInterrupted();
		if (!(ret instanceof InputStream)) throw new TypeError("Resource error: Not a valid \"InputStream\" resource.");
		var handle0 = ret[symbolRscHandle];
		if (!handle0) {
			const rep = (ret[symbolRscRep] ?? ++captureCnt2) >>> 0;
			captureTable2.set(rep, ret);
			handle0 = rscTableCreateOwn(HANDLE_INDEX_SPACES, handleTable2, rep);
		}
		return handle0;
	} catch (err) {
		throw _recordTrap(_jcoComponentRecordTrapContext, 0, err, false);
	}
};
_trampoline9.fnName = "wasi:cli/stdin@0.2.12#getStdin";
const _trampoline10 = function() {
	try {
		_checkMayLeave(_jcoComponentMayLeaveContext, 0);
		let ret;
		try {
			ret = _trackHostOperation(_jcoComponentHostOperationContext, () => getStdout());
		} catch (err) {
			if (!STORE_TRAP.stopped && _jcoSyncCallFailure === null) _jcoSyncCallFailure = { error: err };
			throw err;
		}
		getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).throwIfInterrupted();
		if (!(ret instanceof OutputStream)) throw new TypeError("Resource error: Not a valid \"OutputStream\" resource.");
		var handle0 = ret[symbolRscHandle];
		if (!handle0) {
			const rep = (ret[symbolRscRep] ?? ++captureCnt3) >>> 0;
			captureTable3.set(rep, ret);
			handle0 = rscTableCreateOwn(HANDLE_INDEX_SPACES, handleTable3, rep);
		}
		return handle0;
	} catch (err) {
		throw _recordTrap(_jcoComponentRecordTrapContext, 0, err, false);
	}
};
_trampoline10.fnName = "wasi:cli/stdout@0.2.12#getStdout";
const _trampoline11 = function() {
	try {
		_checkMayLeave(_jcoComponentMayLeaveContext, 0);
		let ret;
		try {
			ret = _trackHostOperation(_jcoComponentHostOperationContext, () => getStderr());
		} catch (err) {
			if (!STORE_TRAP.stopped && _jcoSyncCallFailure === null) _jcoSyncCallFailure = { error: err };
			throw err;
		}
		getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).throwIfInterrupted();
		if (!(ret instanceof OutputStream)) throw new TypeError("Resource error: Not a valid \"OutputStream\" resource.");
		var handle0 = ret[symbolRscHandle];
		if (!handle0) {
			const rep = (ret[symbolRscRep] ?? ++captureCnt3) >>> 0;
			captureTable3.set(rep, ret);
			handle0 = rscTableCreateOwn(HANDLE_INDEX_SPACES, handleTable3, rep);
		}
		return handle0;
	} catch (err) {
		throw _recordTrap(_jcoComponentRecordTrapContext, 0, err, false);
	}
};
_trampoline11.fnName = "wasi:cli/stderr@0.2.12#getStderr";
const _trampoline12 = function(arg0) {
	try {
		_checkMayLeave(_jcoComponentMayLeaveContext, 0);
		let ret;
		try {
			ret = _trackHostOperation(_jcoComponentHostOperationContext, () => subscribeDuration(BigInt.asUintN(64, BigInt(arg0))));
		} catch (err) {
			if (!STORE_TRAP.stopped && _jcoSyncCallFailure === null) _jcoSyncCallFailure = { error: err };
			throw err;
		}
		getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).throwIfInterrupted();
		if (!(ret instanceof Pollable)) throw new TypeError("Resource error: Not a valid \"Pollable\" resource.");
		var handle0 = ret[symbolRscHandle];
		if (!handle0) {
			const rep = (ret[symbolRscRep] ?? ++captureCnt0) >>> 0;
			captureTable0.set(rep, ret);
			handle0 = rscTableCreateOwn(HANDLE_INDEX_SPACES, handleTable0, rep);
		}
		return handle0;
	} catch (err) {
		throw _recordTrap(_jcoComponentRecordTrapContext, 0, err, false);
	}
};
_trampoline12.fnName = "wasi:clocks/monotonic-clock@0.2.12#subscribeDuration";
let exports1;
let memory0;
let realloc0;
const _trampoline13 = function(arg0) {
	try {
		_checkMayLeave(_jcoComponentMayLeaveContext, 0);
		let ret;
		try {
			ret = _trackHostOperation(_jcoComponentHostOperationContext, () => insecureSeed());
		} catch (err) {
			if (!STORE_TRAP.stopped && _jcoSyncCallFailure === null) _jcoSyncCallFailure = { error: err };
			throw err;
		}
		getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).throwIfInterrupted();
		var [tuple0_0, tuple0_1] = ret;
		dataView(_jcoDataViewCacheContext, memory0).setBigInt64(arg0 >>> 0, toUint64(_jcoStrictNumericContext, tuple0_0), true);
		dataView(_jcoDataViewCacheContext, memory0).setBigInt64((arg0 >>> 0) + 8, toUint64(_jcoStrictNumericContext, tuple0_1), true);
		return;
	} catch (err) {
		throw _recordTrap(_jcoComponentRecordTrapContext, 0, err, false);
	}
};
_trampoline13.fnName = "wasi:random/insecure-seed@0.2.12#insecureSeed";
const _trampoline14 = function(arg0, arg1, arg2) {
	try {
		_checkMayLeave(_jcoComponentMayLeaveContext, 0);
		var len3 = arg1;
		var base3 = arg0 >>> 0 >>> 0;
		if (base3 < 0 || len3 < 0 || len3 > 67108863 || base3 > memory0.buffer.byteLength || len3 > Math.floor((memory0.buffer.byteLength - base3) / 4)) throw new WebAssemblyRuntimeError("wasm trap: out of bounds memory access");
		if (base3 % 4 !== 0) throw new TypeError(`list pointer [${base3}] is not aligned to 4`);
		var result3 = [];
		for (let i = 0; i < len3; i++) {
			const base = base3 + i * 4;
			var handle1 = dataView(_jcoDataViewCacheContext, memory0).getInt32(base + 0, true);
			var rep2 = rscTableGet(_jcoResourceTableGetContext, handleTable0, handle1).rep;
			var rsc0 = captureTable0.get(rep2);
			if (!rsc0) {
				rsc0 = Object.create(Pollable.prototype);
				Object.defineProperty(rsc0, symbolRscHandle, {
					writable: true,
					value: handle1
				});
				Object.defineProperty(rsc0, symbolRscRep, {
					writable: true,
					value: rep2
				});
			}
			_jcoCurrentBorrowContext.borrows.push(rsc0);
			result3.push(rsc0);
		}
		let ret;
		try {
			ret = _trackHostOperation(_jcoComponentHostOperationContext, () => poll(result3));
		} catch (err) {
			if (!STORE_TRAP.stopped && _jcoSyncCallFailure === null) _jcoSyncCallFailure = { error: err };
			throw err;
		}
		getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).throwIfInterrupted();
		for (const entry of _jcoCurrentBorrowContext.borrows) {
			const rsc = entry.rsc ?? entry;
			if (entry.drop) {
				if (rsc[symbolRscHandle]) entry.drop(rsc[symbolRscHandle]);
			}
			rsc[symbolRscHandle] = void 0;
		}
		_jcoCurrentBorrowContext.borrows = [];
		var val4 = ret;
		var len4 = val4.length;
		var ptr4 = realloc0(0, 0, 4, len4 * 4);
		ptr4 >>>= 0;
		if (ptr4 % 4 !== 0) throw new WebAssemblyRuntimeError("realloc return: result not aligned");
		{
			const remaining = memory0.buffer.byteLength - ptr4;
			if (remaining < 0 || len4 > Math.floor(remaining / 4)) throw new WebAssemblyRuntimeError("realloc return: beyond end of memory");
		}
		let valData4;
		const valLenBytes4 = len4 * 4;
		if (Array.isArray(val4)) {
			let offset = 0;
			const dv4 = new DataView(memory0.buffer);
			for (const v of val4) {
				_requireValidNumericPrimitive("u32", v);
				dv4.setUint32(ptr4 + offset, v, true);
				offset += 4;
			}
		} else {
			valData4 = new Uint8Array(val4.buffer || val4, val4.byteOffset, valLenBytes4);
			new Uint8Array(memory0.buffer, ptr4, valLenBytes4).set(valData4);
		}
		dataView(_jcoDataViewCacheContext, memory0).setUint32((arg2 >>> 0) + 4, len4, true);
		dataView(_jcoDataViewCacheContext, memory0).setUint32(arg2 >>> 0, ptr4, true);
		return;
	} catch (err) {
		throw _recordTrap(_jcoComponentRecordTrapContext, 0, err, false);
	}
};
_trampoline14.fnName = "wasi:io/poll@0.2.12#poll";
const handleTable1 = [T_FLAG, 0];
handleTable1._createdReps = new Set();
handleTable1._componentIdx = 0;
handleTable1._resourceKind = "host-defined resource";
handleTable1._resourcePeers = handleTable0._resourcePeers ??= [handleTable0];
handleTable1._resourcePeers.push(handleTable1);
const captureTable1 = new Map();
let captureCnt1 = 0;
STORE_TRAP.resourceTables.push({
	handles: handleTable1,
	captures: captureTable1
});
HANDLE_TABLES[1] = handleTable1;
const _trampoline15 = function(arg0, arg1) {
	try {
		_checkMayLeave(_jcoComponentMayLeaveContext, 0);
		var handle1 = arg0;
		var rep2 = rscTableGet(_jcoResourceTableGetContext, handleTable3, handle1).rep;
		var rsc0 = captureTable3.get(rep2);
		if (!rsc0) {
			rsc0 = Object.create(OutputStream.prototype);
			Object.defineProperty(rsc0, symbolRscHandle, {
				writable: true,
				value: handle1
			});
			Object.defineProperty(rsc0, symbolRscRep, {
				writable: true,
				value: rep2
			});
		}
		_jcoCurrentBorrowContext.borrows.push(rsc0);
		let ret;
		try {
			const hostRet3 = _trackHostOperation(_jcoComponentHostOperationContext, () => rsc0.checkWrite());
			ret = hostRet3 !== null && typeof hostRet3 === "object" && (hostRet3.tag === "ok" || hostRet3.tag === "err") ? hostRet3 : {
				tag: "ok",
				val: hostRet3
			};
		} catch (e) {
			if (getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).markTrapped(e)) throw e;
			ret = {
				tag: "err",
				val: getErrorPayload(hasOwnProperty, e)
			};
		}
		getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).throwIfInterrupted();
		for (const entry of _jcoCurrentBorrowContext.borrows) {
			const rsc = entry.rsc ?? entry;
			if (entry.drop) {
				if (rsc[symbolRscHandle]) entry.drop(rsc[symbolRscHandle]);
			}
			rsc[symbolRscHandle] = void 0;
		}
		_jcoCurrentBorrowContext.borrows = [];
		var variant6 = ret;
		switch (variant6.tag) {
			case "ok": {
				const e = variant6.val;
				dataView(_jcoDataViewCacheContext, memory0).setInt8(arg1 >>> 0, 0, true);
				dataView(_jcoDataViewCacheContext, memory0).setBigInt64((arg1 >>> 0) + 8, toUint64(_jcoStrictNumericContext, e), true);
				break;
			}
			case "err": {
				const e = variant6.val;
				dataView(_jcoDataViewCacheContext, memory0).setInt8(arg1 >>> 0, 1, true);
				var variant5 = e;
				switch (variant5.tag) {
					case "last-operation-failed": {
						const e = variant5.val;
						dataView(_jcoDataViewCacheContext, memory0).setInt8((arg1 >>> 0) + 8, 0, true);
						if (!(e instanceof Error$1)) throw new TypeError("Resource error: Not a valid \"Error\" resource.");
						var handle4 = e[symbolRscHandle];
						if (!handle4) {
							const rep = (e[symbolRscRep] ?? ++captureCnt1) >>> 0;
							captureTable1.set(rep, e);
							handle4 = rscTableCreateOwn(HANDLE_INDEX_SPACES, handleTable1, rep);
						}
						dataView(_jcoDataViewCacheContext, memory0).setInt32((arg1 >>> 0) + 12, handle4, true);
						break;
					}
					case "closed":
						dataView(_jcoDataViewCacheContext, memory0).setInt8((arg1 >>> 0) + 8, 1, true);
						break;
					default: throw new TypeError(`invalid variant tag value \`${JSON.stringify(variant5.tag)}\` (received \`${variant5}\`) specified for \`StreamError\``);
				}
				break;
			}
			default: throw new TypeError("invalid variant specified for result");
		}
		return;
	} catch (err) {
		throw _recordTrap(_jcoComponentRecordTrapContext, 0, err, false);
	}
};
_trampoline15.fnName = "wasi:io/streams@0.2.12#checkWrite";
const _trampoline16 = function(arg0, arg1, arg2, arg3) {
	try {
		_checkMayLeave(_jcoComponentMayLeaveContext, 0);
		var handle1 = arg0;
		var rep2 = rscTableGet(_jcoResourceTableGetContext, handleTable3, handle1).rep;
		var rsc0 = captureTable3.get(rep2);
		if (!rsc0) {
			rsc0 = Object.create(OutputStream.prototype);
			Object.defineProperty(rsc0, symbolRscHandle, {
				writable: true,
				value: handle1
			});
			Object.defineProperty(rsc0, symbolRscRep, {
				writable: true,
				value: rep2
			});
		}
		_jcoCurrentBorrowContext.borrows.push(rsc0);
		var ptr3 = arg1 >>> 0 >>> 0;
		var len3 = arg2;
		if (ptr3 < 0 || len3 < 0 || len3 > 0xfffffff || ptr3 > memory0.buffer.byteLength || len3 > Math.floor((memory0.buffer.byteLength - ptr3) / 1)) throw new WebAssemblyRuntimeError("wasm trap: out of bounds memory access");
		if (ptr3 % 1 !== 0) throw new TypeError(`list pointer [${ptr3}] is not aligned to 1`);
		var result3 = new Uint8Array(memory0.buffer, ptr3, len3).slice();
		let ret;
		try {
			const hostRet4 = _trackHostOperation(_jcoComponentHostOperationContext, () => rsc0.write(result3));
			ret = hostRet4 !== null && typeof hostRet4 === "object" && (hostRet4.tag === "ok" || hostRet4.tag === "err") ? hostRet4 : {
				tag: "ok",
				val: hostRet4
			};
		} catch (e) {
			if (getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).markTrapped(e)) throw e;
			ret = {
				tag: "err",
				val: getErrorPayload(hasOwnProperty, e)
			};
		}
		getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).throwIfInterrupted();
		for (const entry of _jcoCurrentBorrowContext.borrows) {
			const rsc = entry.rsc ?? entry;
			if (entry.drop) {
				if (rsc[symbolRscHandle]) entry.drop(rsc[symbolRscHandle]);
			}
			rsc[symbolRscHandle] = void 0;
		}
		_jcoCurrentBorrowContext.borrows = [];
		var variant7 = ret;
		switch (variant7.tag) {
			case "ok":
				variant7.val;
				dataView(_jcoDataViewCacheContext, memory0).setInt8(arg3 >>> 0, 0, true);
				break;
			case "err": {
				const e = variant7.val;
				dataView(_jcoDataViewCacheContext, memory0).setInt8(arg3 >>> 0, 1, true);
				var variant6 = e;
				switch (variant6.tag) {
					case "last-operation-failed": {
						const e = variant6.val;
						dataView(_jcoDataViewCacheContext, memory0).setInt8((arg3 >>> 0) + 4, 0, true);
						if (!(e instanceof Error$1)) throw new TypeError("Resource error: Not a valid \"Error\" resource.");
						var handle5 = e[symbolRscHandle];
						if (!handle5) {
							const rep = (e[symbolRscRep] ?? ++captureCnt1) >>> 0;
							captureTable1.set(rep, e);
							handle5 = rscTableCreateOwn(HANDLE_INDEX_SPACES, handleTable1, rep);
						}
						dataView(_jcoDataViewCacheContext, memory0).setInt32((arg3 >>> 0) + 8, handle5, true);
						break;
					}
					case "closed":
						dataView(_jcoDataViewCacheContext, memory0).setInt8((arg3 >>> 0) + 4, 1, true);
						break;
					default: throw new TypeError(`invalid variant tag value \`${JSON.stringify(variant6.tag)}\` (received \`${variant6}\`) specified for \`StreamError\``);
				}
				break;
			}
			default: throw new TypeError("invalid variant specified for result");
		}
		return;
	} catch (err) {
		throw _recordTrap(_jcoComponentRecordTrapContext, 0, err, false);
	}
};
_trampoline16.fnName = "wasi:io/streams@0.2.12#write";
const _trampoline17 = function(arg0, arg1) {
	try {
		_checkMayLeave(_jcoComponentMayLeaveContext, 0);
		var handle1 = arg0;
		var rep2 = rscTableGet(_jcoResourceTableGetContext, handleTable3, handle1).rep;
		var rsc0 = captureTable3.get(rep2);
		if (!rsc0) {
			rsc0 = Object.create(OutputStream.prototype);
			Object.defineProperty(rsc0, symbolRscHandle, {
				writable: true,
				value: handle1
			});
			Object.defineProperty(rsc0, symbolRscRep, {
				writable: true,
				value: rep2
			});
		}
		_jcoCurrentBorrowContext.borrows.push(rsc0);
		let ret;
		try {
			const hostRet3 = _trackHostOperation(_jcoComponentHostOperationContext, () => rsc0.blockingFlush());
			ret = hostRet3 !== null && typeof hostRet3 === "object" && (hostRet3.tag === "ok" || hostRet3.tag === "err") ? hostRet3 : {
				tag: "ok",
				val: hostRet3
			};
		} catch (e) {
			if (getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).markTrapped(e)) throw e;
			ret = {
				tag: "err",
				val: getErrorPayload(hasOwnProperty, e)
			};
		}
		getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).throwIfInterrupted();
		for (const entry of _jcoCurrentBorrowContext.borrows) {
			const rsc = entry.rsc ?? entry;
			if (entry.drop) {
				if (rsc[symbolRscHandle]) entry.drop(rsc[symbolRscHandle]);
			}
			rsc[symbolRscHandle] = void 0;
		}
		_jcoCurrentBorrowContext.borrows = [];
		var variant6 = ret;
		switch (variant6.tag) {
			case "ok":
				variant6.val;
				dataView(_jcoDataViewCacheContext, memory0).setInt8(arg1 >>> 0, 0, true);
				break;
			case "err": {
				const e = variant6.val;
				dataView(_jcoDataViewCacheContext, memory0).setInt8(arg1 >>> 0, 1, true);
				var variant5 = e;
				switch (variant5.tag) {
					case "last-operation-failed": {
						const e = variant5.val;
						dataView(_jcoDataViewCacheContext, memory0).setInt8((arg1 >>> 0) + 4, 0, true);
						if (!(e instanceof Error$1)) throw new TypeError("Resource error: Not a valid \"Error\" resource.");
						var handle4 = e[symbolRscHandle];
						if (!handle4) {
							const rep = (e[symbolRscRep] ?? ++captureCnt1) >>> 0;
							captureTable1.set(rep, e);
							handle4 = rscTableCreateOwn(HANDLE_INDEX_SPACES, handleTable1, rep);
						}
						dataView(_jcoDataViewCacheContext, memory0).setInt32((arg1 >>> 0) + 8, handle4, true);
						break;
					}
					case "closed":
						dataView(_jcoDataViewCacheContext, memory0).setInt8((arg1 >>> 0) + 4, 1, true);
						break;
					default: throw new TypeError(`invalid variant tag value \`${JSON.stringify(variant5.tag)}\` (received \`${variant5}\`) specified for \`StreamError\``);
				}
				break;
			}
			default: throw new TypeError("invalid variant specified for result");
		}
		return;
	} catch (err) {
		throw _recordTrap(_jcoComponentRecordTrapContext, 0, err, false);
	}
};
_trampoline17.fnName = "wasi:io/streams@0.2.12#blockingFlush";
const _trampoline18 = function(arg0) {
	try {
		_checkMayLeave(_jcoComponentMayLeaveContext, 0);
		let ret;
		try {
			ret = _trackHostOperation(_jcoComponentHostOperationContext, () => getEnvironment());
		} catch (err) {
			if (!STORE_TRAP.stopped && _jcoSyncCallFailure === null) _jcoSyncCallFailure = { error: err };
			throw err;
		}
		getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).throwIfInterrupted();
		var vec3 = ret;
		var len3 = vec3.length;
		var result3 = realloc0(0, 0, 4, len3 * 16);
		result3 >>>= 0;
		if (result3 % 4 !== 0) throw new WebAssemblyRuntimeError("realloc return: result not aligned");
		{
			const remaining = memory0.buffer.byteLength - result3;
			if (remaining < 0 || len3 > Math.floor(remaining / 16)) throw new WebAssemblyRuntimeError("realloc return: beyond end of memory");
		}
		if (result3 < 0 || len3 < 0 || len3 > 0xffffff || result3 > memory0.buffer.byteLength || len3 > Math.floor((memory0.buffer.byteLength - result3) / 16)) throw new WebAssemblyRuntimeError("wasm trap: out of bounds memory access");
		for (let i = 0; i < len3; i++) {
			const e = vec3[i];
			const base = result3 + i * 16;
			var [tuple0_0, tuple0_1] = e;
			var encodeRes = _utf8AllocateAndEncode(TEXT_ENCODER_UTF8, tuple0_0, realloc0, memory0);
			var ptr1 = encodeRes.ptr;
			var len1 = encodeRes.len;
			dataView(_jcoDataViewCacheContext, memory0).setUint32(base + 4, len1, true);
			dataView(_jcoDataViewCacheContext, memory0).setUint32(base + 0, ptr1, true);
			var encodeRes = _utf8AllocateAndEncode(TEXT_ENCODER_UTF8, tuple0_1, realloc0, memory0);
			var ptr2 = encodeRes.ptr;
			var len2 = encodeRes.len;
			dataView(_jcoDataViewCacheContext, memory0).setUint32(base + 12, len2, true);
			dataView(_jcoDataViewCacheContext, memory0).setUint32(base + 8, ptr2, true);
		}
		dataView(_jcoDataViewCacheContext, memory0).setUint32((arg0 >>> 0) + 4, len3, true);
		dataView(_jcoDataViewCacheContext, memory0).setUint32(arg0 >>> 0, result3, true);
		return;
	} catch (err) {
		throw _recordTrap(_jcoComponentRecordTrapContext, 0, err, false);
	}
};
_trampoline18.fnName = "wasi:cli/environment@0.2.12#getEnvironment";
const handleTable4 = [T_FLAG, 0];
handleTable4._createdReps = new Set();
handleTable4._componentIdx = 0;
handleTable4._resourceKind = "host-defined resource";
handleTable4._resourcePeers = handleTable0._resourcePeers ??= [handleTable0];
handleTable4._resourcePeers.push(handleTable4);
const captureTable4 = new Map();
let captureCnt4 = 0;
STORE_TRAP.resourceTables.push({
	handles: handleTable4,
	captures: captureTable4
});
HANDLE_TABLES[4] = handleTable4;
const _trampoline19 = function(arg0) {
	try {
		_checkMayLeave(_jcoComponentMayLeaveContext, 0);
		let ret;
		try {
			ret = _trackHostOperation(_jcoComponentHostOperationContext, () => getTerminalStdin());
		} catch (err) {
			if (!STORE_TRAP.stopped && _jcoSyncCallFailure === null) _jcoSyncCallFailure = { error: err };
			throw err;
		}
		getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).throwIfInterrupted();
		var variant1 = ret;
		if (variant1 === null || variant1 === void 0) dataView(_jcoDataViewCacheContext, memory0).setInt8(arg0 >>> 0, 0, true);
		else {
			const e = variant1;
			dataView(_jcoDataViewCacheContext, memory0).setInt8(arg0 >>> 0, 1, true);
			if (!(e instanceof TerminalInput)) throw new TypeError("Resource error: Not a valid \"TerminalInput\" resource.");
			var handle0 = e[symbolRscHandle];
			if (!handle0) {
				const rep = (e[symbolRscRep] ?? ++captureCnt4) >>> 0;
				captureTable4.set(rep, e);
				handle0 = rscTableCreateOwn(HANDLE_INDEX_SPACES, handleTable4, rep);
			}
			dataView(_jcoDataViewCacheContext, memory0).setInt32((arg0 >>> 0) + 4, handle0, true);
		}
		return;
	} catch (err) {
		throw _recordTrap(_jcoComponentRecordTrapContext, 0, err, false);
	}
};
_trampoline19.fnName = "wasi:cli/terminal-stdin@0.2.12#getTerminalStdin";
const handleTable5 = [T_FLAG, 0];
handleTable5._createdReps = new Set();
handleTable5._componentIdx = 0;
handleTable5._resourceKind = "host-defined resource";
handleTable5._resourcePeers = handleTable0._resourcePeers ??= [handleTable0];
handleTable5._resourcePeers.push(handleTable5);
const captureTable5 = new Map();
let captureCnt5 = 0;
STORE_TRAP.resourceTables.push({
	handles: handleTable5,
	captures: captureTable5
});
HANDLE_TABLES[5] = handleTable5;
const _trampoline20 = function(arg0) {
	try {
		_checkMayLeave(_jcoComponentMayLeaveContext, 0);
		let ret;
		try {
			ret = _trackHostOperation(_jcoComponentHostOperationContext, () => getTerminalStdout());
		} catch (err) {
			if (!STORE_TRAP.stopped && _jcoSyncCallFailure === null) _jcoSyncCallFailure = { error: err };
			throw err;
		}
		getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).throwIfInterrupted();
		var variant1 = ret;
		if (variant1 === null || variant1 === void 0) dataView(_jcoDataViewCacheContext, memory0).setInt8(arg0 >>> 0, 0, true);
		else {
			const e = variant1;
			dataView(_jcoDataViewCacheContext, memory0).setInt8(arg0 >>> 0, 1, true);
			if (!(e instanceof TerminalOutput)) throw new TypeError("Resource error: Not a valid \"TerminalOutput\" resource.");
			var handle0 = e[symbolRscHandle];
			if (!handle0) {
				const rep = (e[symbolRscRep] ?? ++captureCnt5) >>> 0;
				captureTable5.set(rep, e);
				handle0 = rscTableCreateOwn(HANDLE_INDEX_SPACES, handleTable5, rep);
			}
			dataView(_jcoDataViewCacheContext, memory0).setInt32((arg0 >>> 0) + 4, handle0, true);
		}
		return;
	} catch (err) {
		throw _recordTrap(_jcoComponentRecordTrapContext, 0, err, false);
	}
};
_trampoline20.fnName = "wasi:cli/terminal-stdout@0.2.12#getTerminalStdout";
const _trampoline21 = function(arg0) {
	try {
		_checkMayLeave(_jcoComponentMayLeaveContext, 0);
		let ret;
		try {
			ret = _trackHostOperation(_jcoComponentHostOperationContext, () => getTerminalStderr());
		} catch (err) {
			if (!STORE_TRAP.stopped && _jcoSyncCallFailure === null) _jcoSyncCallFailure = { error: err };
			throw err;
		}
		getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).throwIfInterrupted();
		var variant1 = ret;
		if (variant1 === null || variant1 === void 0) dataView(_jcoDataViewCacheContext, memory0).setInt8(arg0 >>> 0, 0, true);
		else {
			const e = variant1;
			dataView(_jcoDataViewCacheContext, memory0).setInt8(arg0 >>> 0, 1, true);
			if (!(e instanceof TerminalOutput)) throw new TypeError("Resource error: Not a valid \"TerminalOutput\" resource.");
			var handle0 = e[symbolRscHandle];
			if (!handle0) {
				const rep = (e[symbolRscRep] ?? ++captureCnt5) >>> 0;
				captureTable5.set(rep, e);
				handle0 = rscTableCreateOwn(HANDLE_INDEX_SPACES, handleTable5, rep);
			}
			dataView(_jcoDataViewCacheContext, memory0).setInt32((arg0 >>> 0) + 4, handle0, true);
		}
		return;
	} catch (err) {
		throw _recordTrap(_jcoComponentRecordTrapContext, 0, err, false);
	}
};
_trampoline21.fnName = "wasi:cli/terminal-stderr@0.2.12#getTerminalStderr";
let exports2;
let postReturn0;
let postReturn1;
let postReturn2;
let compileCompile;
function compile(arg0, arg1, arg2) {
	const callerFailure = _jcoSyncCallFailure;
	_jcoSyncCallFailure = null;
	try {
		getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).throwIfTrapped();
		var encodeRes = _utf8AllocateAndEncode(TEXT_ENCODER_UTF8, arg0, realloc0, memory0);
		var ptr0 = encodeRes.ptr;
		var len0 = encodeRes.len;
		var encodeRes = _utf8AllocateAndEncode(TEXT_ENCODER_UTF8, arg1, realloc0, memory0);
		var ptr1 = encodeRes.ptr;
		var len1 = encodeRes.len;
		var encodeRes = _utf8AllocateAndEncode(TEXT_ENCODER_UTF8, arg2, realloc0, memory0);
		var ptr2 = encodeRes.ptr;
		var len2 = encodeRes.len;
		let ret;
		try {
			ret = compileCompile(ptr0, len0, ptr1, len1, ptr2, len2);
		} catch (err) {
			if (typeof WebAssembly.Exception === "function" && err instanceof WebAssembly.Exception) err = new WebAssemblyRuntimeError("wasm trap: uncaught exception propagated out of component", { cause: err });
			getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).markTrapped(err);
			throw err;
		}
		let variant5;
		switch (dataView(_jcoDataViewCacheContext, memory0).getUint8(ret >>> 0, true)) {
			case 0:
				var ptr3 = dataView(_jcoDataViewCacheContext, memory0).getUint32((ret >>> 0) + 4, true) >>> 0;
				var len3 = dataView(_jcoDataViewCacheContext, memory0).getUint32((ret >>> 0) + 8, true) >>> 0;
				var buffer3 = memory0.buffer;
				if (ptr3 + len3 * 1 > buffer3.byteLength) throw new WebAssemblyRuntimeError("string pointer/length out of bounds of memory");
				variant5 = {
					tag: "ok",
					val: _decodeUtf8(WebAssemblyRuntimeError, TEXT_DECODER_UTF8, new Uint8Array(buffer3, ptr3, len3))
				};
				break;
			case 1:
				var ptr4 = dataView(_jcoDataViewCacheContext, memory0).getUint32((ret >>> 0) + 4, true) >>> 0;
				var len4 = dataView(_jcoDataViewCacheContext, memory0).getUint32((ret >>> 0) + 8, true) >>> 0;
				var buffer4 = memory0.buffer;
				if (ptr4 + len4 * 1 > buffer4.byteLength) throw new WebAssemblyRuntimeError("string pointer/length out of bounds of memory");
				variant5 = {
					tag: "err",
					val: _decodeUtf8(WebAssemblyRuntimeError, TEXT_DECODER_UTF8, new Uint8Array(buffer4, ptr4, len4))
				};
				break;
			default: throw new TypeError("invalid variant discriminant for expected");
		}
		const retCopy = variant5;
		if (_jcoSyncCallFailure !== null) throw _jcoSyncCallFailure.error;
		if (STORE_TRAP.stopped) throw STORE_TRAP.error;
		try {
			postReturn0(ret);
		} catch (err) {
			err = _postReturnTrap(_jcoComponentPostReturnTrapContext, 0, err);
			throw err;
		}
		if (typeof retCopy === "object" && retCopy.tag === "err") throw new ComponentError(retCopy.val);
		return retCopy.val;
	} finally {
		_jcoSyncCallFailure = callerFailure;
	}
}
let compileCompileProject;
function compileProject(arg0, arg1, arg2) {
	const callerFailure = _jcoSyncCallFailure;
	_jcoSyncCallFailure = null;
	try {
		getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).throwIfTrapped();
		var vec3 = arg0;
		var len3 = vec3.length;
		var result3 = realloc0(0, 0, 4, len3 * 16);
		result3 >>>= 0;
		if (result3 % 4 !== 0) throw new WebAssemblyRuntimeError("realloc return: result not aligned");
		{
			const remaining = memory0.buffer.byteLength - result3;
			if (remaining < 0 || len3 > Math.floor(remaining / 16)) throw new WebAssemblyRuntimeError("realloc return: beyond end of memory");
		}
		if (result3 < 0 || len3 < 0 || len3 > 0xffffff || result3 > memory0.buffer.byteLength || len3 > Math.floor((memory0.buffer.byteLength - result3) / 16)) throw new WebAssemblyRuntimeError("wasm trap: out of bounds memory access");
		for (let i = 0; i < len3; i++) {
			const e = vec3[i];
			const base = result3 + i * 16;
			var [tuple0_0, tuple0_1] = e;
			var encodeRes = _utf8AllocateAndEncode(TEXT_ENCODER_UTF8, tuple0_0, realloc0, memory0);
			var ptr1 = encodeRes.ptr;
			var len1 = encodeRes.len;
			dataView(_jcoDataViewCacheContext, memory0).setUint32(base + 4, len1, true);
			dataView(_jcoDataViewCacheContext, memory0).setUint32(base + 0, ptr1, true);
			var encodeRes = _utf8AllocateAndEncode(TEXT_ENCODER_UTF8, tuple0_1, realloc0, memory0);
			var ptr2 = encodeRes.ptr;
			var len2 = encodeRes.len;
			dataView(_jcoDataViewCacheContext, memory0).setUint32(base + 12, len2, true);
			dataView(_jcoDataViewCacheContext, memory0).setUint32(base + 8, ptr2, true);
		}
		var encodeRes = _utf8AllocateAndEncode(TEXT_ENCODER_UTF8, arg1, realloc0, memory0);
		var ptr4 = encodeRes.ptr;
		var len4 = encodeRes.len;
		var encodeRes = _utf8AllocateAndEncode(TEXT_ENCODER_UTF8, arg2, realloc0, memory0);
		var ptr5 = encodeRes.ptr;
		var len5 = encodeRes.len;
		let ret;
		try {
			ret = compileCompileProject(result3, len3, ptr4, len4, ptr5, len5);
		} catch (err) {
			if (typeof WebAssembly.Exception === "function" && err instanceof WebAssembly.Exception) err = new WebAssemblyRuntimeError("wasm trap: uncaught exception propagated out of component", { cause: err });
			getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).markTrapped(err);
			throw err;
		}
		let variant10;
		switch (dataView(_jcoDataViewCacheContext, memory0).getUint8(ret >>> 0, true)) {
			case 0:
				var len8 = dataView(_jcoDataViewCacheContext, memory0).getUint32((ret >>> 0) + 8, true);
				var base8 = dataView(_jcoDataViewCacheContext, memory0).getUint32((ret >>> 0) + 4, true) >>> 0;
				if (base8 < 0 || len8 < 0 || len8 > 0xffffff || base8 > memory0.buffer.byteLength || len8 > Math.floor((memory0.buffer.byteLength - base8) / 16)) throw new WebAssemblyRuntimeError("wasm trap: out of bounds memory access");
				if (base8 % 4 !== 0) throw new TypeError(`list pointer [${base8}] is not aligned to 4`);
				var result8 = [];
				for (let i = 0; i < len8; i++) {
					const base = base8 + i * 16;
					var ptr6 = dataView(_jcoDataViewCacheContext, memory0).getUint32(base + 0, true) >>> 0;
					var len6 = dataView(_jcoDataViewCacheContext, memory0).getUint32(base + 4, true) >>> 0;
					var buffer6 = memory0.buffer;
					if (ptr6 + len6 * 1 > buffer6.byteLength) throw new WebAssemblyRuntimeError("string pointer/length out of bounds of memory");
					var result6 = _decodeUtf8(WebAssemblyRuntimeError, TEXT_DECODER_UTF8, new Uint8Array(buffer6, ptr6, len6));
					var ptr7 = dataView(_jcoDataViewCacheContext, memory0).getUint32(base + 8, true) >>> 0;
					var len7 = dataView(_jcoDataViewCacheContext, memory0).getUint32(base + 12, true) >>> 0;
					var buffer7 = memory0.buffer;
					if (ptr7 + len7 * 1 > buffer7.byteLength) throw new WebAssemblyRuntimeError("string pointer/length out of bounds of memory");
					var result7 = _decodeUtf8(WebAssemblyRuntimeError, TEXT_DECODER_UTF8, new Uint8Array(buffer7, ptr7, len7));
					result8.push([result6, result7]);
				}
				variant10 = {
					tag: "ok",
					val: result8
				};
				break;
			case 1:
				var ptr9 = dataView(_jcoDataViewCacheContext, memory0).getUint32((ret >>> 0) + 4, true) >>> 0;
				var len9 = dataView(_jcoDataViewCacheContext, memory0).getUint32((ret >>> 0) + 8, true) >>> 0;
				var buffer9 = memory0.buffer;
				if (ptr9 + len9 * 1 > buffer9.byteLength) throw new WebAssemblyRuntimeError("string pointer/length out of bounds of memory");
				variant10 = {
					tag: "err",
					val: _decodeUtf8(WebAssemblyRuntimeError, TEXT_DECODER_UTF8, new Uint8Array(buffer9, ptr9, len9))
				};
				break;
			default: throw new TypeError("invalid variant discriminant for expected");
		}
		const retCopy = variant10;
		if (_jcoSyncCallFailure !== null) throw _jcoSyncCallFailure.error;
		if (STORE_TRAP.stopped) throw STORE_TRAP.error;
		try {
			postReturn1(ret);
		} catch (err) {
			err = _postReturnTrap(_jcoComponentPostReturnTrapContext, 0, err);
			throw err;
		}
		if (typeof retCopy === "object" && retCopy.tag === "err") throw new ComponentError(retCopy.val);
		return retCopy.val;
	} finally {
		_jcoSyncCallFailure = callerFailure;
	}
}
let compileEmitIr;
function emitIr(arg0) {
	const callerFailure = _jcoSyncCallFailure;
	_jcoSyncCallFailure = null;
	try {
		getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).throwIfTrapped();
		var encodeRes = _utf8AllocateAndEncode(TEXT_ENCODER_UTF8, arg0, realloc0, memory0);
		var ptr0 = encodeRes.ptr;
		var len0 = encodeRes.len;
		let ret;
		try {
			ret = compileEmitIr(ptr0, len0);
		} catch (err) {
			if (typeof WebAssembly.Exception === "function" && err instanceof WebAssembly.Exception) err = new WebAssemblyRuntimeError("wasm trap: uncaught exception propagated out of component", { cause: err });
			getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).markTrapped(err);
			throw err;
		}
		let variant3;
		switch (dataView(_jcoDataViewCacheContext, memory0).getUint8(ret >>> 0, true)) {
			case 0:
				var ptr1 = dataView(_jcoDataViewCacheContext, memory0).getUint32((ret >>> 0) + 4, true) >>> 0;
				var len1 = dataView(_jcoDataViewCacheContext, memory0).getUint32((ret >>> 0) + 8, true) >>> 0;
				var buffer1 = memory0.buffer;
				if (ptr1 + len1 * 1 > buffer1.byteLength) throw new WebAssemblyRuntimeError("string pointer/length out of bounds of memory");
				variant3 = {
					tag: "ok",
					val: _decodeUtf8(WebAssemblyRuntimeError, TEXT_DECODER_UTF8, new Uint8Array(buffer1, ptr1, len1))
				};
				break;
			case 1:
				var ptr2 = dataView(_jcoDataViewCacheContext, memory0).getUint32((ret >>> 0) + 4, true) >>> 0;
				var len2 = dataView(_jcoDataViewCacheContext, memory0).getUint32((ret >>> 0) + 8, true) >>> 0;
				var buffer2 = memory0.buffer;
				if (ptr2 + len2 * 1 > buffer2.byteLength) throw new WebAssemblyRuntimeError("string pointer/length out of bounds of memory");
				variant3 = {
					tag: "err",
					val: _decodeUtf8(WebAssemblyRuntimeError, TEXT_DECODER_UTF8, new Uint8Array(buffer2, ptr2, len2))
				};
				break;
			default: throw new TypeError("invalid variant discriminant for expected");
		}
		const retCopy = variant3;
		if (_jcoSyncCallFailure !== null) throw _jcoSyncCallFailure.error;
		if (STORE_TRAP.stopped) throw STORE_TRAP.error;
		try {
			postReturn0(ret);
		} catch (err) {
			err = _postReturnTrap(_jcoComponentPostReturnTrapContext, 0, err);
			throw err;
		}
		if (typeof retCopy === "object" && retCopy.tag === "err") throw new ComponentError(retCopy.val);
		return retCopy.val;
	} finally {
		_jcoSyncCallFailure = callerFailure;
	}
}
let compileTargets;
function targets() {
	const callerFailure = _jcoSyncCallFailure;
	_jcoSyncCallFailure = null;
	try {
		getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).throwIfTrapped();
		let ret;
		try {
			ret = compileTargets();
		} catch (err) {
			if (typeof WebAssembly.Exception === "function" && err instanceof WebAssembly.Exception) err = new WebAssemblyRuntimeError("wasm trap: uncaught exception propagated out of component", { cause: err });
			getOrCreateAsyncState(_jcoComponentStateLookupContext, 0).markTrapped(err);
			throw err;
		}
		var len1 = dataView(_jcoDataViewCacheContext, memory0).getUint32((ret >>> 0) + 4, true);
		var base1 = dataView(_jcoDataViewCacheContext, memory0).getUint32(ret >>> 0, true) >>> 0;
		if (base1 < 0 || len1 < 0 || len1 > 33554431 || base1 > memory0.buffer.byteLength || len1 > Math.floor((memory0.buffer.byteLength - base1) / 8)) throw new WebAssemblyRuntimeError("wasm trap: out of bounds memory access");
		if (base1 % 4 !== 0) throw new TypeError(`list pointer [${base1}] is not aligned to 4`);
		var result1 = [];
		for (let i = 0; i < len1; i++) {
			const base = base1 + i * 8;
			var ptr0 = dataView(_jcoDataViewCacheContext, memory0).getUint32(base + 0, true) >>> 0;
			var len0 = dataView(_jcoDataViewCacheContext, memory0).getUint32(base + 4, true) >>> 0;
			var buffer0 = memory0.buffer;
			if (ptr0 + len0 * 1 > buffer0.byteLength) throw new WebAssemblyRuntimeError("string pointer/length out of bounds of memory");
			var result0 = _decodeUtf8(WebAssemblyRuntimeError, TEXT_DECODER_UTF8, new Uint8Array(buffer0, ptr0, len0));
			result1.push(result0);
		}
		if (_jcoSyncCallFailure !== null) throw _jcoSyncCallFailure.error;
		if (STORE_TRAP.stopped) throw STORE_TRAP.error;
		const retCopy = result1;
		try {
			postReturn2(ret);
		} catch (err) {
			err = _postReturnTrap(_jcoComponentPostReturnTrapContext, 0, err);
			throw err;
		}
		return retCopy;
	} finally {
		_jcoSyncCallFailure = callerFailure;
	}
}
function trampoline0(handle) {
	const handleEntry = rscTableRemove(_jcoResourceRemoveContext, handleTable1, handle);
	if (handleEntry.own) {
		const rsc = captureTable1.get(handleEntry.rep);
		if (rsc) {
			captureTable1.delete(handleEntry.rep);
			STORE_TRAP.disposed.add(rsc);
			if (rsc[symbolDispose]) rsc[symbolDispose]();
		} else if (Error$1[symbolCabiDispose]) Error$1[symbolCabiDispose](handleEntry.rep);
	}
}
function trampoline1(handle) {
	const handleEntry = rscTableRemove(_jcoResourceRemoveContext, handleTable0, handle);
	if (handleEntry.own) {
		const rsc = captureTable0.get(handleEntry.rep);
		if (rsc) {
			captureTable0.delete(handleEntry.rep);
			STORE_TRAP.disposed.add(rsc);
			if (rsc[symbolDispose]) rsc[symbolDispose]();
		} else if (Pollable[symbolCabiDispose]) Pollable[symbolCabiDispose](handleEntry.rep);
	}
}
function trampoline2(handle) {
	const handleEntry = rscTableRemove(_jcoResourceRemoveContext, handleTable2, handle);
	if (handleEntry.own) {
		const rsc = captureTable2.get(handleEntry.rep);
		if (rsc) {
			captureTable2.delete(handleEntry.rep);
			STORE_TRAP.disposed.add(rsc);
			if (rsc[symbolDispose]) rsc[symbolDispose]();
		} else if (InputStream[symbolCabiDispose]) InputStream[symbolCabiDispose](handleEntry.rep);
	}
}
function trampoline3(handle) {
	const handleEntry = rscTableRemove(_jcoResourceRemoveContext, handleTable3, handle);
	if (handleEntry.own) {
		const rsc = captureTable3.get(handleEntry.rep);
		if (rsc) {
			captureTable3.delete(handleEntry.rep);
			STORE_TRAP.disposed.add(rsc);
			if (rsc[symbolDispose]) rsc[symbolDispose]();
		} else if (OutputStream[symbolCabiDispose]) OutputStream[symbolCabiDispose](handleEntry.rep);
	}
}
function trampoline4(handle) {
	const handleEntry = rscTableRemove(_jcoResourceRemoveContext, handleTable4, handle);
	if (handleEntry.own) {
		const rsc = captureTable4.get(handleEntry.rep);
		if (rsc) {
			captureTable4.delete(handleEntry.rep);
			STORE_TRAP.disposed.add(rsc);
			if (rsc[symbolDispose]) rsc[symbolDispose]();
		} else if (TerminalInput[symbolCabiDispose]) TerminalInput[symbolCabiDispose](handleEntry.rep);
	}
}
function trampoline5(handle) {
	const handleEntry = rscTableRemove(_jcoResourceRemoveContext, handleTable5, handle);
	if (handleEntry.own) {
		const rsc = captureTable5.get(handleEntry.rep);
		if (rsc) {
			captureTable5.delete(handleEntry.rep);
			STORE_TRAP.disposed.add(rsc);
			if (rsc[symbolDispose]) rsc[symbolDispose]();
		} else if (TerminalOutput[symbolCabiDispose]) TerminalOutput[symbolCabiDispose](handleEntry.rep);
	}
}
const trampoline6 = _trampoline6;
const trampoline7 = _trampoline7;
const trampoline8 = _trampoline8;
const trampoline9 = _trampoline9;
const trampoline10 = _trampoline10;
const trampoline11 = _trampoline11;
const trampoline12 = _trampoline12;
const trampoline13 = _trampoline13;
const trampoline14 = _trampoline14;
const trampoline15 = _trampoline15;
const trampoline16 = _trampoline16;
const trampoline17 = _trampoline17;
const trampoline18 = _trampoline18;
const trampoline19 = _trampoline19;
const trampoline20 = _trampoline20;
const trampoline21 = _trampoline21;
await (async () => {
	try {
		const module0 = fetchCompile(_jcoFetchCompileContext, new URL("./mitosis_rs_component.core.wasm", import.meta.url));
		Promise.resolve(module0).catch(() => {});
		const module1 = base64Compile(_jcoBase64CompileContext, "AGFzbQEAAAABFwRgAX8AYAN/f38AYAJ/fwBgBH9/f38AAwoJAAECAwIAAAAABAUBcAEJCQcwCgEwAAABMQABATIAAgEzAAMBNAAEATUABQE2AAYBNwAHATgACAgkaW1wb3J0cwEACmkJCQAgAEEAEQAACw0AIAAgASACQQERAQALCwAgACABQQIRAgALDwAgACABIAIgA0EDEQMACwsAIAAgAUEEEQIACwkAIABBBREAAAsJACAAQQYRAAALCQAgAEEHEQAACwkAIABBCBEAAAsALwlwcm9kdWNlcnMBDHByb2Nlc3NlZC1ieQENd2l0LWNvbXBvbmVudAcwLjI1NC4w");
		Promise.resolve(module1).catch(() => {});
		const module2 = base64Compile(_jcoBase64CompileContext, "AGFzbQEAAAABFwRgAX8AYAN/f38AYAJ/fwBgBH9/f38AAj0KAAEwAAAAATEAAQABMgACAAEzAAMAATQAAgABNQAAAAE2AAAAATcAAAABOAAAAAgkaW1wb3J0cwFwAQkJCQ8BAEEACwkAAQIDBAUGBwgALwlwcm9kdWNlcnMBDHByb2Nlc3NlZC1ieQENd2l0LWNvbXBvbmVudAcwLjI1NC4w");
		Promise.resolve(module2).catch(() => {});
		const instanceFlags0 = new WebAssembly.Global({
			value: "i32",
			mutable: true
		}, 1);
		INSTANCE_FLAGS.set(0, instanceFlags0);
		({exports: exports0} = await instantiateCore(WebAssembly, await module1));
		({exports: exports1} = await instantiateCore(WebAssembly, await module0, {
			__proto__: null,
			["wasi:cli/environment@0.2.0"]: {
				__proto__: null,
				["get-environment"]: Object.assign(exports0["5"], { _jcoMaySuspend: false })
			},
			["wasi:cli/exit@0.2.0"]: {
				__proto__: null,
				["exit"]: Object.assign(trampoline6, { _jcoMaySuspend: false })
			},
			["wasi:cli/stderr@0.2.0"]: {
				__proto__: null,
				["get-stderr"]: Object.assign(trampoline11, { _jcoMaySuspend: false })
			},
			["wasi:cli/stdin@0.2.0"]: {
				__proto__: null,
				["get-stdin"]: Object.assign(trampoline9, { _jcoMaySuspend: false })
			},
			["wasi:cli/stdout@0.2.0"]: {
				__proto__: null,
				["get-stdout"]: Object.assign(trampoline10, { _jcoMaySuspend: false })
			},
			["wasi:cli/terminal-input@0.2.0"]: {
				__proto__: null,
				["[resource-drop]terminal-input"]: Object.assign(_guardTrap(_jcoComponentRecordTrapContext, 0, _guardMayLeave(_jcoComponentMayLeaveContext, 0, trampoline4), true), { _jcoMaySuspend: false })
			},
			["wasi:cli/terminal-output@0.2.0"]: {
				__proto__: null,
				["[resource-drop]terminal-output"]: Object.assign(_guardTrap(_jcoComponentRecordTrapContext, 0, _guardMayLeave(_jcoComponentMayLeaveContext, 0, trampoline5), true), { _jcoMaySuspend: false })
			},
			["wasi:cli/terminal-stderr@0.2.0"]: {
				__proto__: null,
				["get-terminal-stderr"]: Object.assign(exports0["8"], { _jcoMaySuspend: false })
			},
			["wasi:cli/terminal-stdin@0.2.0"]: {
				__proto__: null,
				["get-terminal-stdin"]: Object.assign(exports0["6"], { _jcoMaySuspend: false })
			},
			["wasi:cli/terminal-stdout@0.2.0"]: {
				__proto__: null,
				["get-terminal-stdout"]: Object.assign(exports0["7"], { _jcoMaySuspend: false })
			},
			["wasi:clocks/monotonic-clock@0.2.0"]: {
				__proto__: null,
				["subscribe-duration"]: Object.assign(trampoline12, { _jcoMaySuspend: false })
			},
			["wasi:io/error@0.2.0"]: {
				__proto__: null,
				["[resource-drop]error"]: Object.assign(_guardTrap(_jcoComponentRecordTrapContext, 0, _guardMayLeave(_jcoComponentMayLeaveContext, 0, trampoline0), true), { _jcoMaySuspend: false })
			},
			["wasi:io/poll@0.2.0"]: {
				__proto__: null,
				["[method]pollable.block"]: Object.assign(trampoline7, { _jcoMaySuspend: false }),
				["[resource-drop]pollable"]: Object.assign(_guardTrap(_jcoComponentRecordTrapContext, 0, _guardMayLeave(_jcoComponentMayLeaveContext, 0, trampoline1), true), { _jcoMaySuspend: false }),
				["poll"]: Object.assign(exports0["1"], { _jcoMaySuspend: false })
			},
			["wasi:io/streams@0.2.0"]: {
				__proto__: null,
				["[method]output-stream.blocking-flush"]: Object.assign(exports0["4"], { _jcoMaySuspend: false }),
				["[method]output-stream.check-write"]: Object.assign(exports0["2"], { _jcoMaySuspend: false }),
				["[method]output-stream.subscribe"]: Object.assign(trampoline8, { _jcoMaySuspend: false }),
				["[method]output-stream.write"]: Object.assign(exports0["3"], { _jcoMaySuspend: false }),
				["[resource-drop]input-stream"]: Object.assign(_guardTrap(_jcoComponentRecordTrapContext, 0, _guardMayLeave(_jcoComponentMayLeaveContext, 0, trampoline2), true), { _jcoMaySuspend: false }),
				["[resource-drop]output-stream"]: Object.assign(_guardTrap(_jcoComponentRecordTrapContext, 0, _guardMayLeave(_jcoComponentMayLeaveContext, 0, trampoline3), true), { _jcoMaySuspend: false })
			},
			["wasi:random/insecure-seed@0.2.12"]: {
				__proto__: null,
				["insecure-seed"]: Object.assign(exports0["0"], { _jcoMaySuspend: false })
			}
		}));
		memory0 = exports1.memory;
		realloc0 = guardCannotLeave(_jcoThreadLookupContext, 0, (oldPtr, oldSize, align, newSize) => exports1.cabi_realloc(oldPtr, oldSize, align, newSize) >>> 0, true);
		let hasJspi = false;
		try {
			hasJspi = typeof WebAssembly !== "undefined" && typeof WebAssembly.promising === "function";
		} catch {}
		if (hasJspi) try {
			guardCannotLeave(_jcoThreadLookupContext, 0, WebAssembly.promising(exports1.cabi_realloc), true);
		} catch (err) {}
		({exports: exports2} = await instantiateCore(WebAssembly, await module2, {
			__proto__: null,
			[""]: {
				__proto__: null,
				["$imports"]: exports0.$imports,
				["0"]: Object.assign(trampoline13, { _jcoMaySuspend: false }),
				["1"]: Object.assign(trampoline14, { _jcoMaySuspend: false }),
				["2"]: Object.assign(trampoline15, { _jcoMaySuspend: false }),
				["3"]: Object.assign(trampoline16, { _jcoMaySuspend: false }),
				["4"]: Object.assign(trampoline17, { _jcoMaySuspend: false }),
				["5"]: Object.assign(trampoline18, { _jcoMaySuspend: false }),
				["6"]: Object.assign(trampoline19, { _jcoMaySuspend: false }),
				["7"]: Object.assign(trampoline20, { _jcoMaySuspend: false }),
				["8"]: Object.assign(trampoline21, { _jcoMaySuspend: false })
			}
		}));
		postReturn0 = guardCannotLeave(_jcoThreadLookupContext, 0, exports1["cabi_post_mitosis:compiler/compile#compile"], false);
		if (hasJspi) try {
			guardCannotLeave(_jcoThreadLookupContext, 0, WebAssembly.promising(exports1["cabi_post_mitosis:compiler/compile#compile"]), false);
		} catch (err) {}
		postReturn1 = guardCannotLeave(_jcoThreadLookupContext, 0, exports1["cabi_post_mitosis:compiler/compile#compile-project"], false);
		if (hasJspi) try {
			guardCannotLeave(_jcoThreadLookupContext, 0, WebAssembly.promising(exports1["cabi_post_mitosis:compiler/compile#compile-project"]), false);
		} catch (err) {}
		postReturn2 = guardCannotLeave(_jcoThreadLookupContext, 0, exports1["cabi_post_mitosis:compiler/compile#targets"], false);
		if (hasJspi) try {
			guardCannotLeave(_jcoThreadLookupContext, 0, WebAssembly.promising(exports1["cabi_post_mitosis:compiler/compile#targets"]), false);
		} catch (err) {}
		compileCompile = exports1["mitosis:compiler/compile#compile"];
		compileCompileProject = exports1["mitosis:compiler/compile#compile-project"];
		compileEmitIr = exports1["mitosis:compiler/compile#emit-ir"];
		compileTargets = exports1["mitosis:compiler/compile#targets"];
	} catch (e) {
		if (typeof WebAssembly !== "undefined" && typeof WebAssembly.SuspendError === "function" && e instanceof WebAssembly.SuspendError) throw new WebAssembly.RuntimeError("cannot block a synchronous task before returning");
		throw e;
	}
})();
const compile$1 = {
	compile,
	compileProject,
	emitIr,
	targets
};
export { compile$1 as compile, compile$1 as "mitosis:compiler/compile" };
export const _util = {
	stop: _stopInstance.bind(void 0, _jcoComponentStopContext),
	whenIdle: _whenIdle.bind(void 0, _jcoComponentIdleContext),
	isComponentError: (value) => value instanceof ComponentError
};
