use std::{
    collections::VecDeque,
    future::{Future, poll_fn},
    pin::Pin,
    task::Poll,
};

struct Slot<F: Future> {
    future: Option<Pin<Box<F>>>,
    output: Option<F::Output>,
}

pub struct OrderedBatch<I: Iterator>
where
    I::Item: Future,
{
    input: I,
    slots: VecDeque<Slot<I::Item>>,
    concurrency: usize,
    scheduling: bool,
}

impl<I: Iterator> OrderedBatch<I>
where
    I::Item: Future,
{
    pub fn new(input: I, concurrency: usize) -> Self {
        Self {
            input,
            slots: VecDeque::new(),
            concurrency: concurrency.max(1),
            scheduling: true,
        }
    }

    pub async fn finish_in_flight(&mut self) -> Vec<<I::Item as Future>::Output> {
        self.scheduling = false;
        let mut results = Vec::new();
        while let Some(result) = self.next().await {
            results.push(result);
        }
        results
    }

    pub async fn next(&mut self) -> Option<<I::Item as Future>::Output> {
        poll_fn(|context| {
            loop {
                let mut active = self
                    .slots
                    .iter()
                    .filter(|slot| slot.future.is_some())
                    .count();
                let buffer_limit = self.concurrency.saturating_mul(2);
                while self.scheduling
                    && active < self.concurrency
                    && self.slots.len() < buffer_limit
                {
                    let Some(future) = self.input.next() else {
                        self.scheduling = false;
                        break;
                    };
                    self.slots.push_back(Slot {
                        future: Some(Box::pin(future)),
                        output: None,
                    });
                    active += 1;
                }
                let mut completed = false;
                for slot in &mut self.slots {
                    if let Some(future) = slot.future.as_mut()
                        && let Poll::Ready(output) = future.as_mut().poll(context)
                    {
                        slot.future = None;
                        slot.output = Some(output);
                        completed = true;
                    }
                }
                let can_refill = completed && self.scheduling && self.slots.len() < buffer_limit;
                match self.slots.front() {
                    None => return Poll::Ready(None),
                    Some(slot) if slot.output.is_some() => {
                        return Poll::Ready(self.slots.pop_front().and_then(|slot| slot.output));
                    }
                    Some(_) if can_refill => {
                        continue;
                    }
                    Some(_) => return Poll::Pending,
                }
            }
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use crate::{lookup::cedict, refinement::reconciliation::Reconciliation};

    use tokio::sync::Notify;

    use super::OrderedBatch;
    use std::{
        cell::{Cell, RefCell},
        time::Duration,
    };

    #[tokio::test]
    async fn limits_in_flight_work() {
        let active = Cell::new(0usize);
        let peak = Cell::new(0usize);
        let mut batch = OrderedBatch::new(
            (0..8).map(|ordinal| {
                let active = &active;
                let peak = &peak;
                async move {
                    active.set(active.get() + 1);
                    peak.set(peak.get().max(active.get()));
                    tokio::task::yield_now().await;
                    active.set(active.get() - 1);
                    ordinal
                }
            }),
            2,
        );
        for ordinal in 0..8 {
            assert_eq!(batch.next().await, Some(ordinal));
        }
        assert_eq!(batch.next().await, None);
        assert_eq!(peak.get(), 2);
    }

    #[tokio::test]
    async fn polls_concurrently_but_returns_in_source_order() {
        let finished = RefCell::new(Vec::new());
        let mut batch = OrderedBatch::new(
            [30, 1, 2].into_iter().enumerate().map(|(id, delay)| {
                let finished = &finished;
                async move {
                    tokio::time::sleep(Duration::from_millis(delay)).await;
                    finished.borrow_mut().push(id);
                    id
                }
            }),
            3,
        );
        assert_eq!(batch.next().await, Some(0));
        assert_eq!(finished.borrow().last(), Some(&0));
        assert_eq!(finished.borrow().len(), 3);
        assert_eq!(batch.next().await, Some(1));
        assert_eq!(batch.next().await, Some(2));
        assert_eq!(batch.next().await, None);
    }

    #[tokio::test]
    async fn completed_later_jobs_release_worker_capacity_before_ordered_publication() {
        let completed = RefCell::new(Vec::new());
        let release_first = Notify::new();
        let mut jobs = OrderedBatch::new(
            (0..6).map(|ordinal| {
                let completed = &completed;
                let release_first = &release_first;
                async move {
                    if ordinal == 0 {
                        release_first.notified().await;
                    }
                    completed.borrow_mut().push(ordinal);
                    if ordinal == 3 {
                        release_first.notify_one();
                    }
                    ordinal
                }
            }),
            2,
        );
        assert_eq!(
            tokio::time::timeout(Duration::from_secs(1), jobs.next())
                .await
                .unwrap(),
            Some(0)
        );
        assert_eq!(*completed.borrow(), vec![1, 2, 3, 0]);
        for ordinal in 1..6 {
            assert_eq!(jobs.next().await, Some(ordinal));
        }
        assert_eq!(jobs.next().await, None);
    }

    #[tokio::test]
    async fn draining_finishes_only_started_jobs() {
        let started = RefCell::new(Vec::new());
        let finished = RefCell::new(Vec::new());
        let mut batch = OrderedBatch::new(
            (0..8).map(|ordinal| {
                let started = &started;
                let finished = &finished;
                async move {
                    started.borrow_mut().push(ordinal);
                    if ordinal != 0 {
                        tokio::task::yield_now().await;
                    }
                    finished.borrow_mut().push(ordinal);
                    ordinal
                }
            }),
            3,
        );
        assert_eq!(batch.next().await, Some(0));
        assert_eq!(batch.finish_in_flight().await, vec![1, 2]);
        assert_eq!(*started.borrow(), vec![0, 1, 2]);
        assert_eq!(*finished.borrow(), vec![0, 1, 2]);
        assert_eq!(batch.next().await, None);
    }

    #[tokio::test]
    async fn cross_window_alias_never_allocates_an_independent_inference_job() {
        let graph = Reconciliation::from_records(&[
            cedict("甲 甲 [jia3] /abbr. for 乙[yi3]/", 1).unwrap(),
            cedict("丙 丙 [bing3] /independent definition/", 2).unwrap(),
            cedict("乙 乙 [yi3] /definition/", 51).unwrap(),
        ])
        .unwrap();
        let calls = RefCell::new(Vec::new());
        let mut jobs = OrderedBatch::new(
            [1, 2, 51].into_iter().map(|ordinal| {
                let graph = &graph;
                let calls = &calls;
                async move {
                    let group = graph.group(ordinal).unwrap().unwrap();
                    if group.owner == ordinal {
                        calls.borrow_mut().push(group.preferred);
                        tokio::task::yield_now().await;
                    }
                    (ordinal, group.owner)
                }
            }),
            2,
        );
        assert_eq!(jobs.next().await, Some((1, 1)));
        assert_eq!(jobs.next().await, Some((2, 2)));
        assert_eq!(jobs.next().await, Some((51, 1)));
        assert_eq!(jobs.next().await, None);
        assert_eq!(*calls.borrow(), vec![51, 2]);
    }
}
