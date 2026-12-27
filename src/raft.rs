use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher, RandomState};
use std::ops::Range;

pub const HEARTBEAT_TICKS: u32 = 1;
pub const ELECTION_TICKS: Range<u32> = 10..20;

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub term: u64,
    pub data: Vec<u8>,
}

pub trait Log {
    fn last_index(&self) -> u64;
    fn term(&self, index: u64) -> u64;
    fn entries(&self, first: u64, last: u64) -> Vec<Entry>;
}

pub struct Message {
    pub from: u64,
    pub to: u64,
    pub term: u64,
    pub kind: Kind,
}

#[derive(Clone)]
pub enum Kind {
    Vote { last_index: u64, last_term: u64 },
    VoteResponse { granted: bool },
    Append { prev_index: u64, prev_term: u64, entries: Vec<Entry>, commit: u64 },
    AppendResponse { match_index: Option<u64> },
}

pub struct Ready<'a, L: Log> {
    node: &'a mut Node<L>,
    pub term_vote: Option<(u64, Option<u64>)>,
    pub append: Option<(u64, Vec<Entry>)>,
    pub commit: Option<u64>,
}

enum Role {
    Follower,
    Candidate { votes: HashSet<u64> },
    Leader { progress: HashMap<u64, Progress> },
}

struct Progress {
    next: u64,
    matched: u64,
}

pub struct Node<L: Log> {
    id: u64,
    peers: Vec<u64>,
    log: L,
    term: u64,
    vote: Option<u64>,
    commit: u64,
    role: Role,
    elapsed: u32,
    timeout: u32,
    unstable_first: u64,
    unstable: Vec<Entry>,
    reported_term_vote: (u64, Option<u64>),
    reported_commit: u64,
    messages: Vec<Message>,
}

impl<L: Log> Node<L> {
    pub fn new(id: u64, peers: Vec<u64>, term: u64, vote: Option<u64>, log: L) -> Self {
        assert!(peers.contains(&id));
        let unstable_first = log.last_index() + 1;
        Node {
            id,
            peers,
            log,
            term,
            vote,
            commit: 0,
            role: Role::Follower,
            elapsed: 0,
            timeout: random_timeout(),
            unstable_first,
            unstable: Vec::new(),
            reported_term_vote: (term, vote),
            reported_commit: 0,
            messages: Vec::new(),
        }
    }

    pub fn tick(&mut self) {
        self.elapsed += 1;
        match self.role {
            Role::Leader { .. } => {
                if self.elapsed >= HEARTBEAT_TICKS {
                    self.elapsed = 0;
                    self.broadcast_append();
                }
            }
            Role::Follower | Role::Candidate { .. } => {
                if self.elapsed >= self.timeout {
                    self.campaign();
                }
            }
        }
    }

    pub fn step(&mut self, message: Message) {
        assert_eq!(message.to, self.id);
        assert!(self.peers.contains(&message.from));

        if message.term > self.term {
            self.term = message.term;
            self.vote = None;
            self.role = Role::Follower;
        }
        if message.term < self.term {
            match message.kind {
                Kind::Vote { .. } => self.send(message.from, Kind::VoteResponse { granted: false }),
                Kind::Append { .. } => self.send(message.from, Kind::AppendResponse { match_index: None }),
                Kind::VoteResponse { .. } | Kind::AppendResponse { .. } => {}
            }
            return;
        }

        match message.kind {
            Kind::Vote { last_index, last_term } => {
                let up_to_date = (last_term, last_index) >= (self.last_term(), self.last_index());
                let granted = up_to_date && self.vote.is_none_or(|v| v == message.from);
                if granted && self.vote.is_none() {
                    self.vote = Some(message.from);
                    self.elapsed = 0;
                }
                self.send(message.from, Kind::VoteResponse { granted });
            }
            Kind::VoteResponse { granted } => {
                if granted {
                    self.count_vote(message.from);
                }
            }
            Kind::Append { prev_index, prev_term, entries, commit } => {
                self.role = Role::Follower;
                self.elapsed = 0;
                let match_index = self.accept(prev_index, prev_term, entries);
                if let Some(last_new) = match_index
                    && commit > self.commit
                {
                    self.commit = commit.min(last_new);
                }
                self.send(message.from, Kind::AppendResponse { match_index });
            }
            Kind::AppendResponse { match_index } => {
                let Role::Leader { progress } = &mut self.role else { return };
                let peer = progress.get_mut(&message.from).unwrap();
                match match_index {
                    Some(index) => {
                        peer.matched = peer.matched.max(index);
                        peer.next = peer.next.max(index + 1);
                        self.maybe_commit();
                    }
                    None => peer.next = (peer.next - 1).max(peer.matched + 1),
                }
            }
        }
    }

    pub fn propose(&mut self, data: Vec<u8>) -> Result<(), ()> {
        if !matches!(self.role, Role::Leader { .. }) {
            return Err(());
        }
        self.unstable.push(Entry { term: self.term, data });
        self.broadcast_append();
        Ok(())
    }

    pub fn ready(&mut self) -> Ready<'_, L> {
        let term_vote = (self.term, self.vote);
        let term_vote = (term_vote != self.reported_term_vote).then_some(term_vote);
        let append = (!self.unstable.is_empty()).then(|| (self.unstable_first - 1, self.unstable.clone()));
        let commit = (self.commit > self.reported_commit).then_some(self.commit);
        Ready { node: self, term_vote, append, commit }
    }

    fn campaign(&mut self) {
        self.term += 1;
        self.vote = Some(self.id);
        self.elapsed = 0;
        self.timeout = random_timeout();
        self.role = Role::Candidate { votes: HashSet::new() };
        let kind = Kind::Vote { last_index: self.last_index(), last_term: self.last_term() };
        for peer in self.others() {
            self.send(peer, kind.clone());
        }
        self.count_vote(self.id);
    }

    fn count_vote(&mut self, from: u64) {
        let majority = self.majority();
        let Role::Candidate { votes } = &mut self.role else { return };
        votes.insert(from);
        if votes.len() >= majority {
            let next = self.last_index() + 1;
            let progress = self.peers.iter().map(|&peer| (peer, Progress { next, matched: 0 })).collect();
            self.role = Role::Leader { progress };
            self.elapsed = 0;
            self.propose(Vec::new()).unwrap();
        }
    }

    fn accept(&mut self, prev_index: u64, prev_term: u64, entries: Vec<Entry>) -> Option<u64> {
        if prev_index > self.last_index() || self.term_at(prev_index) != prev_term {
            return None;
        }
        let last_new = prev_index + entries.len() as u64;
        for (index, entry) in (prev_index + 1..).zip(entries.iter()) {
            if index > self.last_index() || self.term_at(index) != entry.term {
                self.truncate_after(index - 1);
                self.unstable.extend_from_slice(&entries[(index - prev_index - 1) as usize..]);
                break;
            }
        }
        Some(last_new)
    }

    fn truncate_after(&mut self, index: u64) {
        if index + 1 >= self.unstable_first {
            self.unstable.truncate((index + 1 - self.unstable_first) as usize);
        } else {
            self.unstable.clear();
            self.unstable_first = index + 1;
        }
    }

    fn maybe_commit(&mut self) {
        let Role::Leader { progress } = &self.role else { return };
        let mut matched: Vec<u64> = progress.values().map(|p| p.matched).collect();
        matched.sort_unstable_by(|a, b| b.cmp(a));
        let index = matched[self.majority() - 1];
        if index > self.commit && self.term_at(index) == self.term {
            self.commit = index;
        }
    }

    fn broadcast_append(&mut self) {
        for peer in self.others() {
            let Role::Leader { progress } = &self.role else { unreachable!() };
            let next = progress[&peer].next;
            let kind = Kind::Append {
                prev_index: next - 1,
                prev_term: self.term_at(next - 1),
                entries: self.entries_from(next),
                commit: self.commit,
            };
            self.send(peer, kind);
        }
    }

    fn send(&mut self, to: u64, kind: Kind) {
        self.messages.push(Message { from: self.id, to, term: self.term, kind });
    }

    fn others(&self) -> Vec<u64> {
        self.peers.iter().copied().filter(|&peer| peer != self.id).collect()
    }

    fn majority(&self) -> usize {
        self.peers.len() / 2 + 1
    }

    fn last_index(&self) -> u64 {
        self.unstable_first + self.unstable.len() as u64 - 1
    }

    fn last_term(&self) -> u64 {
        self.term_at(self.last_index())
    }

    fn term_at(&self, index: u64) -> u64 {
        if index >= self.unstable_first {
            self.unstable[(index - self.unstable_first) as usize].term
        } else {
            self.log.term(index)
        }
    }

    fn entries_from(&self, first: u64) -> Vec<Entry> {
        let mut entries = Vec::new();
        if first < self.unstable_first {
            entries = self.log.entries(first, self.unstable_first - 1);
        }
        let skip = first.saturating_sub(self.unstable_first) as usize;
        entries.extend_from_slice(&self.unstable[skip..]);
        entries
    }
}

fn random_timeout() -> u32 {
    let random = RandomState::new().hash_one(());
    ELECTION_TICKS.start + (random % ELECTION_TICKS.len() as u64) as u32
}

impl<L: Log> Ready<'_, L> {
    pub fn advance(self) -> Vec<Message> {
        let node = self.node;
        node.reported_term_vote = (node.term, node.vote);
        node.reported_commit = node.commit;
        let last = node.last_index();
        node.unstable_first = last + 1;
        node.unstable.clear();
        if let Role::Leader { progress } = &mut node.role {
            progress.get_mut(&node.id).unwrap().matched = last;
            node.maybe_commit();
        }
        std::mem::take(&mut node.messages)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::rc::Rc;

    #[derive(Default)]
    struct Disk {
        term: u64,
        vote: Option<u64>,
        log: Vec<Entry>,
    }

    #[derive(Clone, Default)]
    struct Store(Rc<RefCell<Disk>>);

    impl Log for Store {
        fn last_index(&self) -> u64 {
            self.0.borrow().log.len() as u64
        }

        fn term(&self, index: u64) -> u64 {
            if index == 0 { 0 } else { self.0.borrow().log[index as usize - 1].term }
        }

        fn entries(&self, first: u64, last: u64) -> Vec<Entry> {
            self.0.borrow().log[first as usize - 1..last as usize].to_vec()
        }
    }

    struct Cluster {
        nodes: Vec<Option<Node<Store>>>,
        stores: Vec<Store>,
        network: VecDeque<Message>,
        cut: HashSet<u64>,
        leaders: HashMap<u64, HashSet<u64>>,
        commits: HashMap<u64, u64>,
    }

    impl Cluster {
        fn new(size: u64) -> Self {
            let stores: Vec<Store> = (0..size).map(|_| Store::default()).collect();
            let mut cluster = Cluster {
                nodes: Vec::new(),
                stores,
                network: VecDeque::new(),
                cut: HashSet::new(),
                leaders: HashMap::new(),
                commits: HashMap::new(),
            };
            cluster.nodes = (0..size).map(|id| Some(cluster.boot(id))).collect();
            cluster
        }

        fn boot(&self, id: u64) -> Node<Store> {
            let store = self.stores[id as usize].clone();
            let (term, vote) = {
                let disk = store.0.borrow();
                (disk.term, disk.vote)
            };
            let peers = (0..self.stores.len() as u64).collect();
            Node::new(id, peers, term, vote, store)
        }

        fn node(&mut self, id: u64) -> &mut Node<Store> {
            self.nodes[id as usize].as_mut().unwrap()
        }

        fn process(&mut self, id: u64) {
            let store = self.stores[id as usize].clone();
            let ready = self.node(id).ready();
            {
                let mut disk = store.0.borrow_mut();
                if let Some((term, vote)) = ready.term_vote {
                    disk.term = term;
                    disk.vote = vote;
                }
                if let Some((after, entries)) = &ready.append {
                    disk.log.truncate(*after as usize);
                    disk.log.extend_from_slice(entries);
                }
            }
            let commit = ready.commit;
            let messages = ready.advance();
            if let Some(commit) = commit {
                self.commits.insert(id, commit);
            }
            let node = self.node(id);
            if matches!(node.role, Role::Leader { .. }) {
                let term = node.term;
                self.leaders.entry(term).or_default().insert(id);
            }
            self.network.extend(messages);
        }

        fn deliver_all(&mut self) {
            while let Some(message) = self.network.pop_front() {
                self.deliver(message);
            }
        }

        fn deliver(&mut self, message: Message) {
            let to = message.to;
            if self.cut.contains(&to) || self.cut.contains(&message.from) || self.nodes[to as usize].is_none() {
                return;
            }
            self.node(to).step(message);
            self.process(to);
        }

        fn propose(&mut self, id: u64, data: &[u8]) {
            self.node(id).propose(data.to_vec()).unwrap();
            self.process(id);
        }

        fn tick(&mut self, id: u64) {
            self.node(id).tick();
            self.process(id);
        }

        fn campaign(&mut self, id: u64) {
            let term = self.node(id).term;
            while self.node(id).term == term {
                self.tick(id);
            }
        }

        fn elect(&mut self, id: u64) {
            self.campaign(id);
            self.deliver_all();
            assert!(matches!(self.node(id).role, Role::Leader { .. }));
        }

        fn crash(&mut self, id: u64) {
            self.nodes[id as usize] = None;
        }

        fn restart(&mut self, id: u64) {
            self.nodes[id as usize] = Some(self.boot(id));
        }

        fn log(&self, id: u64) -> Vec<Entry> {
            self.stores[id as usize].0.borrow().log.clone()
        }

        fn assert_one_leader_per_term(&self) {
            for leaders in self.leaders.values() {
                assert!(leaders.len() <= 1);
            }
        }
    }

    #[test]
    fn entry_stored_by_majority_is_committed() {
        let mut cluster = Cluster::new(3);
        cluster.cut.insert(2);
        cluster.elect(0);
        cluster.propose(0, b"a");
        cluster.deliver_all();

        let log = cluster.log(0);
        assert_eq!(log.last().unwrap().data, b"a");
        assert_eq!(cluster.commits[&0], log.len() as u64);
        assert_eq!(cluster.log(1), log);
    }

    #[test]
    fn followers_learn_commit() {
        let mut cluster = Cluster::new(3);
        cluster.elect(0);
        cluster.propose(0, b"a");
        cluster.deliver_all();
        cluster.tick(0);
        cluster.deliver_all();

        let last = cluster.log(0).len() as u64;
        for id in 0..3 {
            assert_eq!(cluster.commits[&id], last);
            assert_eq!(cluster.log(id), cluster.log(0));
        }
    }

    #[test]
    fn proposal_to_non_leader_is_rejected() {
        let mut cluster = Cluster::new(3);
        cluster.elect(0);
        assert_eq!(cluster.node(1).propose(b"a".to_vec()), Err(()));
    }

    #[test]
    fn restarted_voter_does_not_vote_twice_in_a_term() {
        let mut cluster = Cluster::new(3);
        cluster.campaign(0);
        cluster.campaign(2);
        let from_0 = cluster.network.iter().position(|m| m.from == 0 && m.to == 1).unwrap();
        let request = cluster.network.remove(from_0).unwrap();
        cluster.deliver(request);

        cluster.crash(1);
        cluster.restart(1);
        cluster.deliver_all();

        assert_eq!(cluster.leaders[&1], HashSet::from([0]));
        cluster.assert_one_leader_per_term();
    }

    #[test]
    fn committed_entry_is_in_every_later_leader_log() {
        let mut cluster = Cluster::new(3);
        cluster.cut.insert(2);
        cluster.elect(0);
        cluster.propose(0, b"a");
        cluster.deliver_all();
        let committed = cluster.log(0);
        assert_eq!(cluster.commits[&0], committed.len() as u64);

        cluster.crash(0);
        cluster.cut.clear();
        cluster.campaign(2);
        cluster.campaign(2);
        cluster.deliver_all();
        assert!(!matches!(cluster.node(2).role, Role::Leader { .. }));

        cluster.elect(1);
        let log = cluster.log(1);
        assert_eq!(log[..committed.len()], committed[..]);
        cluster.assert_one_leader_per_term();
    }
}
