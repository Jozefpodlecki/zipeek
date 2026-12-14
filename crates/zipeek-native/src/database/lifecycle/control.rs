use std::{
    env,
    sync::{Arc, atomic::{AtomicU64, Ordering}},
    time::{Duration, Instant},
};
use tokio::{sync::watch, time};
use zipeek_db::{
    contracts::{DictionaryRequestIdentity, QueryStopReason},
    native::InterruptHandle,
};

use crate::database::DatabaseError;

static NEXT_REQUEST_ID: AtomicU64 = AtomicU64::new(1);
const INTERRUPT_RETRY: Duration = Duration::from_millis(25);

#[derive(Clone, Copy)]
pub struct QueryDeadlines {
    queue: Duration,
    execution: Duration,
}

impl QueryDeadlines {
    pub fn from_environment() -> Result<Self, DatabaseError> {
        Ok(Self {
            queue: deadline("ZIPEEK_DUCKDB_INTERACTIVE_QUEUE_TIMEOUT_MS", 10_000)?,
            execution: deadline("ZIPEEK_DUCKDB_INTERACTIVE_EXECUTION_TIMEOUT_MS", 30_000)?,
        })
    }
}

fn deadline(name: &str, default: u64) -> Result<Duration, DatabaseError> {
    let value = match env::var(name) {
        Ok(value) => value.parse::<u64>()
            .map_err(|_| DatabaseError::Operation(format!("Invalid {name}")))?,
        Err(env::VarError::NotPresent) => default,
        Err(error) => return Err(DatabaseError::Operation(format!("Invalid {name}: {error}"))),
    };
    if !(1..=600_000).contains(&value) {
        return Err(DatabaseError::Operation(format!("{name} must be between 1 and 600000 ms")));
    }
    Ok(Duration::from_millis(value))
}

#[derive(Default)]
struct State {
    started: Option<Instant>,
    interrupt: Option<InterruptHandle>,
    stop: Option<QueryStopReason>,
    finished: bool,
}

pub struct QueryControl {
    id: u64,
    identity: DictionaryRequestIdentity,
    queued_at: Instant,
    deadlines: QueryDeadlines,
    operation: watch::Receiver<Option<QueryStopReason>>,
    state: watch::Sender<State>,
}

impl QueryControl {
    pub fn new(
        identity: DictionaryRequestIdentity,
        operation: watch::Receiver<Option<QueryStopReason>>,
        deadlines: QueryDeadlines,
    ) -> Arc<Self> {
        let (state, _) = watch::channel(State::default());
        Arc::new(Self {
            id: NEXT_REQUEST_ID.fetch_add(1, Ordering::Relaxed),
            identity,
            queued_at: Instant::now(),
            deadlines,
            operation,
            state,
        })
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn identity(&self) -> &DictionaryRequestIdentity {
        &self.identity
    }

    pub fn queued_at(&self) -> Instant {
        self.queued_at
    }

    pub fn started_at(&self) -> Option<Instant> {
        self.state.borrow().started
    }

    fn deadline(&self, state: &State) -> (Instant, QueryStopReason) {
        match state.started {
            Some(started) => (started + self.deadlines.execution, QueryStopReason::ExecutionDeadlineExceeded),
            None => (self.queued_at + self.deadlines.queue, QueryStopReason::QueueDeadlineExceeded),
        }
    }

    fn refresh_state(&self, state: &mut State, operation_stop: Option<QueryStopReason>) -> bool {
        if state.finished || state.stop.is_some() {
            return false;
        }
        let (deadline, reason) = self.deadline(state);
        state.stop = operation_stop.or_else(|| (Instant::now() >= deadline).then_some(reason));
        state.stop.is_some()
    }

    pub fn stop_reason(&self) -> Option<QueryStopReason> {
        let operation_stop = *self.operation.borrow();
        self.state.send_if_modified(|state| self.refresh_state(state, operation_stop));
        self.state.borrow().stop
    }

    pub fn check(&self) -> Result<(), DatabaseError> {
        self.stop_reason().map_or(Ok(()), |reason| Err(reason.into()))
    }

    fn stop(&self, reason: QueryStopReason) {
        self.state.send_if_modified(|state| {
            if state.finished || state.stop.is_some() {
                return false;
            }
            state.stop = Some(reason);
            true
        });
    }

    pub fn admit(&self, interrupt: InterruptHandle) -> Result<(), DatabaseError> {
        let operation_stop = *self.operation.borrow();
        let mut result = Ok(());
        self.state.send_modify(|state| {
            self.refresh_state(state, operation_stop);
            if let Some(reason) = state.stop {
                result = Err(reason.into());
            } else if state.finished || state.started.is_some() {
                result = Err(DatabaseError::Operation("Invalid dictionary request admission".into()));
            } else {
                state.started = Some(Instant::now());
                state.interrupt = Some(interrupt);
            }
        });
        result
    }

    /// Close the interrupt lease before the worker may use this connection again.
    pub fn finish<T>(&self, result: Result<T, DatabaseError>) -> Result<T, DatabaseError> {
        let operation_stop = *self.operation.borrow();
        let mut stop = None;
        self.state.send_modify(|state| {
            self.refresh_state(state, operation_stop);
            state.interrupt = None;
            state.finished = true;
            stop = state.stop;
        });
        match stop {
            Some(reason) => Err(reason.into()),
            None => result,
        }
    }

    /// The read guard spans the driver call. Finishing takes the write lock, so a delayed
    /// interrupt cannot reach the next request on the same connection.
    fn interrupt(&self) -> Result<(), String> {
        let state = self.state.borrow();
        if state.stop.is_some() && !state.finished {
            if let Some(handle) = &state.interrupt {
                handle.interrupt().map_err(|error| error.to_string())?;
            }
        }
        Ok(())
    }

    pub async fn wait_stopped(&self) -> QueryStopReason {
        let mut changes = self.state.subscribe();
        loop {
            if let Some(reason) = changes.borrow_and_update().stop {
                return reason;
            }
            // Self owns the sender throughout this wait.
            let _ = changes.changed().await;
        }
    }

    /// Independent of the IPC response future and the blocking SQL worker. Repeated
    /// interruption covers the race where the first interrupt reaches an idle connection
    /// immediately before DuckDB starts a statement.
    pub async fn supervise(self: Arc<Self>) {
        let mut changes = self.state.subscribe();
        let mut operation = self.operation.clone();
        let mut reported_interrupt_error = false;
        loop {
            let operation_stop = *operation.borrow_and_update();
            self.state.send_if_modified(|state| self.refresh_state(state, operation_stop));
            let (finished, stopped, running, deadline) = {
                let state = changes.borrow_and_update();
                (state.finished, state.stop.is_some(), state.interrupt.is_some(), self.deadline(&state).0)
            };
            if finished || stopped && !running {
                return;
            }
            if stopped {
                if let Err(error) = self.interrupt() {
                    if !reported_interrupt_error {
                        eprintln!("WARN DuckDB interruption failed request_id={}: {error}", self.id);
                        reported_interrupt_error = true;
                    }
                }
                tokio::select! {
                    _ = changes.changed() => {},
                    _ = time::sleep(INTERRUPT_RETRY) => {},
                }
            } else {
                tokio::select! {
                    _ = changes.changed() => {},
                    result = operation.changed() => {
                        if result.is_err() {
                            // A superseded generation's sender may have closed after notifying.
                            let reason = operation.borrow().unwrap_or(QueryStopReason::Cancelled);
                            self.stop(reason);
                        }
                    },
                    _ = time::sleep_until(deadline.into()) => {},
                }
            }
        }
    }
}

/// A dropped native IPC future abandons only its own read, never durable operations.
pub struct QueryWaitGuard(Arc<QueryControl>);

impl QueryWaitGuard {
    pub fn new(control: Arc<QueryControl>) -> Self {
        Self(control)
    }
}

/// Ensures the interrupt lease is closed even during unwinding of the worker.
pub struct QueryWorkerGuard<'a>(&'a QueryControl);

impl<'a> QueryWorkerGuard<'a> {
    pub fn new(control: &'a QueryControl) -> Self {
        Self(control)
    }
}

impl Drop for QueryWorkerGuard<'_> {
    fn drop(&mut self) {
        let _ = self.0.finish::<()>(Err(DatabaseError::WorkerUnavailable));
    }
}

impl Drop for QueryWaitGuard {
    fn drop(&mut self) {
        self.0.stop(QueryStopReason::Cancelled);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zipeek_db::native::{Environment, Parameters, StorageLocation};

    fn control(queue: Duration, execution: Duration) -> (watch::Sender<Option<QueryStopReason>>, Arc<QueryControl>) {
        let (sender, receiver) = watch::channel(None);
        let control = QueryControl::new(
            DictionaryRequestIdentity { scope: "00000000-0000-0000-0000-000000000001".into(), generation: 1 },
            receiver,
            QueryDeadlines { queue, execution },
        );
        (sender, control)
    }

    #[tokio::test]
    async fn supervisor_expires_a_queued_request_without_worker_progress() {
        let (_sender, control) = control(Duration::from_millis(5), Duration::from_secs(1));
        let supervisor = tokio::spawn(control.clone().supervise());
        let reason = time::timeout(Duration::from_secs(2), control.wait_stopped()).await.unwrap();
        assert_eq!(reason, QueryStopReason::QueueDeadlineExceeded);
        supervisor.await.unwrap();
        assert!(control.started_at().is_none());
    }

    #[tokio::test]
    async fn abandoning_response_stops_only_its_request() {
        let (sender, control) = control(Duration::from_secs(5), Duration::from_secs(5));
        let supervisor = tokio::spawn(control.clone().supervise());
        drop(QueryWaitGuard::new(control.clone()));
        assert_eq!(control.wait_stopped().await, QueryStopReason::Cancelled);
        supervisor.await.unwrap();
        assert_eq!(*sender.borrow(), None);
    }

    #[test]
    fn expired_queue_never_receives_an_interrupt_lease() {
        let (_sender, control) = control(Duration::ZERO, Duration::from_secs(1));
        let connection = Environment::new().unwrap().open(StorageLocation::InMemory).unwrap().connect().unwrap();
        assert_eq!(control.admit(connection.interrupt_handle()), Err(DatabaseError::QueueDeadlineExceeded));
        assert!(control.started_at().is_none());
        assert_eq!(control.finish(Ok(())), Err(DatabaseError::QueueDeadlineExceeded));
    }

    #[test]
    fn execution_deadline_and_completion_are_terminal() {
        let (_sender, control) = control(Duration::from_secs(1), Duration::ZERO);
        let connection = Environment::new().unwrap().open(StorageLocation::InMemory).unwrap().connect().unwrap();
        control.admit(connection.interrupt_handle()).unwrap();
        assert_eq!(control.check(), Err(DatabaseError::ExecutionDeadlineExceeded));
        assert_eq!(control.finish(Ok(())), Err(DatabaseError::ExecutionDeadlineExceeded));
        control.stop(QueryStopReason::Cancelled);
        assert_eq!(control.stop_reason(), Some(QueryStopReason::ExecutionDeadlineExceeded));
    }

    #[test]
    fn interrupt_lease_is_cleared_before_next_query() {
        let (sender, control) = control(Duration::from_secs(5), Duration::from_secs(5));
        let connection = Environment::new().unwrap().open(StorageLocation::InMemory).unwrap().connect().unwrap();
        control.admit(connection.interrupt_handle()).unwrap();
        let mut query = connection.query("SELECT * FROM range(0, 100000)", Parameters::None).unwrap();
        assert!(query.next_chunk().unwrap().is_some());
        sender.send_replace(Some(QueryStopReason::Superseded));
        assert_eq!(control.check(), Err(DatabaseError::Superseded));
        let cancellation = control.clone();
        std::thread::spawn(move || cancellation.interrupt().unwrap()).join().unwrap();
        assert!(query.next_chunk().is_err());
        drop(query);
        assert_eq!(control.finish(Ok(())), Err(DatabaseError::Superseded));
        let mut next = connection.query("SELECT * FROM range(0, 100000)", Parameters::None).unwrap();
        assert!(next.next_chunk().unwrap().is_some());
        // A delayed callback for the old request is harmless, even while the next is live.
        control.interrupt().unwrap();
        assert!(next.next_chunk().unwrap().is_some());
    }

    #[test]
    fn successful_completion_cannot_be_changed_by_late_cancellation() {
        let (sender, control) = control(Duration::from_secs(5), Duration::from_secs(5));
        assert_eq!(control.finish(Ok(42)), Ok(42));
        sender.send_replace(Some(QueryStopReason::Cancelled));
        assert_eq!(control.stop_reason(), None);
    }
}
