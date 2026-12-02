# Scheduler-Architektur

Scheduler-Verantwortung anhand vorhandener Kerneldateien trennen. `scheduler.rs` (DA-HEFT/Accelerator/Load scheduling) und `user_sched.rs` (Ring-3 scheduling) haben unterschiedliche Aufgaben; nicht vereinheitlichen oder gegeneinander austauschen.

Erfassen: owner, scheduling domain, policy, priority, preemption, fairness, affinity, SMP synchronization, timer integration, starvation, real-time guarantees und evidence.