use async_trait::async_trait;
use gw_core::ports::FlowInvoker;
use gw_core::{Fault, MessageContext};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

type Flow = Arc<dyn Fn(&mut MessageContext) -> Result<(), Fault> + Send + Sync>;

/// A `FlowInvoker` for tests. It records which shared flows were called
/// and runs a closure for those a test has scripted; any other flow
/// succeeds without doing anything.
#[derive(Default)]
pub struct FakeFlowInvoker {
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    flows: HashMap<String, Flow>,
    calls: Vec<String>,
}

impl FakeFlowInvoker {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// What the shared flow `name` does when it is invoked.
    pub fn on<F>(&self, name: &str, flow: F)
    where
        F: Fn(&mut MessageContext) -> Result<(), Fault> + Send + Sync + 'static,
    {
        self.lock().flows.insert(name.to_string(), Arc::new(flow));
    }

    /// Makes the shared flow `name` raise `fault`.
    pub fn fail(&self, name: &str, fault: Fault) {
        self.on(name, move |_| Err(fault.clone()));
    }

    /// The names of the flows invoked so far, oldest first.
    pub fn calls(&self) -> Vec<String> {
        self.lock().calls.clone()
    }
}

#[async_trait]
impl FlowInvoker for FakeFlowInvoker {
    async fn invoke(&self, shared_flow: &str, ctx: &mut MessageContext) -> Result<(), Fault> {
        let flow = {
            let mut state = self.lock();
            state.calls.push(shared_flow.to_string());
            state.flows.get(shared_flow).cloned()
        };
        match flow {
            Some(flow) => flow(ctx),
            None => Ok(()),
        }
    }
}
