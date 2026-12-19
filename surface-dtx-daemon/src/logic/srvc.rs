use crate::logic::{
    Adapter,
    AtHandle,
    BaseInfo,
    CancelReason,
    DeviceMode,
    DtHandle,
    DtcHandle,
    HandlerAbort,
    LatchState,
    LatchStatus,
};
use crate::service::{ServiceHandle, Event};

use anyhow::Result;


pub struct ServiceAdapter {
    service: ServiceHandle,
}

impl ServiceAdapter {
    pub fn new(service: ServiceHandle) -> Self {
        Self { service }
    }
}

impl Adapter for ServiceAdapter {
    fn set_state(&mut self, mode: DeviceMode, base: BaseInfo, latch: LatchState) {
        self.service.set_base_info(base);
        self.service.set_latch_status(latch.into());
        self.service.set_device_mode(mode);
    }

    fn on_base_state(&mut self, info: BaseInfo) -> Result<()> {
        self.service.set_base_info(info);
        Ok(())
    }

    fn on_latch_status(&mut self, status: LatchStatus) -> Result<()> {
        self.service.set_latch_status(status);
        Ok(())
    }

    fn on_device_mode(&mut self, mode: DeviceMode) -> Result<()> {
        self.service.set_device_mode(mode);
        Ok(())
    }

    fn request_inhibited(&mut self, reason: CancelReason) -> Result<()> {
        self.service.emit_event(Event::DetachmentInhibited { reason });
        Ok(())
    }

    fn detachment_start(&mut self, _handle: DtHandle) -> Result<()> {
        self.service.emit_event(Event::DetachmentStart);
        Ok(())
    }

    fn detachment_ready(&mut self) -> Result<()> {
        self.service.emit_event(Event::DetachmentReady);
        Ok(())
    }

    fn detachment_complete(&mut self) -> Result<()> {
        self.service.emit_event(Event::DetachmentComplete);
        Ok(())
    }

    fn detachment_aborted(&mut self, abort: &HandlerAbort) -> Result<()> {
        self.service.emit_event(Event::DetachmentAborted { abort: abort.clone() });
        Ok(())
    }

    fn detachment_cancel(&mut self, reason: CancelReason) -> Result<()> {
        self.service.emit_event(Event::DetachmentCancel { reason });
        Ok(())
    }

    fn detachment_cancel_start(&mut self, _handle: DtcHandle) -> Result<()> {
        self.service.emit_event(Event::DetachmentCancelStart);
        Ok(())
    }

    fn detachment_cancel_complete(&mut self) -> Result<()> {
        self.service.emit_event(Event::DetachmentCancelComplete);
        Ok(())
    }

    fn detachment_cancel_timeout(&mut self) -> Result<()> {
        self.service.emit_event(Event::DetachmentCancelTimeout);
        Ok(())
    }

    fn detachment_unexpected(&mut self) -> Result<()> {
        self.service.emit_event(Event::DetachmentUnexpected);
        Ok(())
    }

    fn attachment_start(&mut self, _handle: AtHandle) -> Result<()> {
        self.service.emit_event(Event::AttachmentStart);
        Ok(())
    }

    fn attachment_complete(&mut self) -> Result<()> {
        self.service.emit_event(Event::AttachmentComplete);
        Ok(())
    }

    fn attachment_timeout(&mut self) -> Result<()> {
        self.service.emit_event(Event::AttachmentTimeout);
        Ok(())
    }
}
