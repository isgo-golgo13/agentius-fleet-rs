# Messages on the fleet bus: how the orchestrator hands a task to an agent in
# another process.
#
# This is the wire contract behind `fleet-bus::Bus`. Iteration 1 ships the
# schema as the record of intent and delivers tasks in-process (`LocalBus`);
# code generation and the QUIC transport land with the networked bus.

@0xc8f1d3a57e269b40;

enum Capability {
  demandForecast  @0;
  inventory       @1;
  procurement     @2;
  routing         @3;
  carrierTracking @4;
  customs         @5;
  exceptions      @6;
}

struct FleetEvent {
  union {
    shipmentDelayed :group {
      shipment @0 :Text;
      days     @1 :UInt32;
    }
    stockLow :group {
      sku    @2 :Text;
      onHand @3 :UInt32;
    }
    demandSpike :group {
      sku    @4 :Text;
      factor @5 :Float32;
    }
    customsHold :group {
      shipment @6 :Text;
    }
  }
}

struct TaskRequest {
  id         @0 :UInt64;
  parent     :union {
    none @1 :Void;
    task @2 :UInt64;
  }
  capability @3 :Capability;
  event      @4 :FleetEvent;
}

struct TaskOutcome {
  union {
    completed     @0 :Text;
    delegated     @1 :List(Capability);
    needsApproval @2 :Text;
    deferred      @3 :Text;
    failed        @4 :Text;
  }
}

interface Agent {
  handle @0 (task :TaskRequest) -> (outcome :TaskOutcome);
}
