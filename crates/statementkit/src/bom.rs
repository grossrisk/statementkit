//! UTF-8 BOM preamble probe shared by the CSV and XML readers.

#[derive(Default)]
pub(crate) struct Bom {
    acc: Vec<u8>,
    done: bool,
}

pub(crate) enum Probe<'a> {
    Pending,
    Ready(Vec<u8>, &'a [u8]),
}

impl Bom {
    pub(crate) fn done(&self) -> bool {
        self.done
    }

    /// Probe the first three bytes of the stream.
    pub(crate) fn probe<'a>(&mut self, data: &'a [u8]) -> Probe<'a> {
        let take = (3 - self.acc.len()).min(data.len());
        self.acc.extend_from_slice(&data[..take]);
        let rest = &data[take..];
        if self.acc.len() < 3 {
            return Probe::Pending;
        }
        self.done = true;
        let head = std::mem::take(&mut self.acc);
        let replay = if head == b"\xEF\xBB\xBF" {
            Vec::new()
        } else {
            head
        };
        Probe::Ready(replay, rest)
    }

    /// End of stream before three bytes arrived: replay the buffered head.
    pub(crate) fn finish(&mut self) -> Vec<u8> {
        self.done = true;
        std::mem::take(&mut self.acc)
    }
}
