---
name: low-resource-engineering
description: Apply PulseLune Studio resource priorities when developing or reviewing its gaming sender, OBS receiver, network, audio, video and settings components.
---

# Resource priorities

1. On the gaming PC, minimize CPU, GPU, RAM, disk I/O and wakeups first. Prefer hardware encoding when supported, event-driven capture, bounded queues and on-demand work. Measure interference with game frame times.
2. On the streaming PC, use available hardware resources to preserve picture and audio quality. Keep OBS render and audio threads responsive and move blocking I/O and expensive work off them.
3. Adapt bitrate and buffering to network conditions. Bound memory and discard stale frames when appropriate. Avoid accumulating temporary files.
4. Compare CPU, GPU, RAM, frame times, dropped frames and latency before and after changes on both PCs. Record hardware and network conditions. Treat unmeasured gains as unverified.
