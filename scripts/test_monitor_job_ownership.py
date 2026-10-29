"""Pure explicit kernel-Job ownership contracts; no real process actions."""
import unittest
from monitor_process_ownership import Ownership
from test_monitor_process_ownership import Backend

class JobBackend(Backend):
    def __init__(self,rows):
        super().__init__(rows);self.members={1,2};self.job_valid=True;self.candidates=[1,2]
    def job_pids(self,job):return self.candidates if self.job_valid and job==99 else None
    def in_job(self,handle,job):
        if not self.job_valid or job!=99:return None
        return self.handles[handle][0] in self.members

class JobOwnership(unittest.TestCase):
    def test_first_seen_kernel_member_survives_parent_exit(self):
        b=JobBackend({1:(0,100,'root'),2:(1,110,'child')});root=b.open(1)
        o=Ownership(b,1,root,job_handle=99)
        b.handles[root][2]=False;b.rows.pop(1);b.candidates=[2]
        live=o.observe(b.table())
        self.assertIn((2,110),live,'specific kernel Job member must be admitted even when its parent exited before first observation')
        self.assertFalse(o.uncertain)

    def setup_owner(self):
        b=JobBackend({1:(0,100,'root'),2:(1,110,'child'),3:(0,120,'negative')})
        return b,Ownership(b,1,b.open(1),job_handle=99)

    def test_false_membership_is_sticky_and_never_acted(self):
        b,o=self.setup_owner();b.candidates=[1,2,3]
        self.assertNotIn((3,120),o.observe(b.table()));self.assertTrue(o.uncertain)
        b.members.add(3)
        self.assertNotIn((3,120),o.observe(b.table()));self.assertEqual(b.actions,[])

    def test_closed_job_denies_sample_and_action(self):
        b,o=self.setup_owner();item=o.observe(b.table())[(2,110)];b.job_valid=False
        self.assertIsNone(o.sample(item));self.assertFalse(o.terminate(item));self.assertEqual(b.actions,[])

    def test_membership_loss_after_admission_stays_denied(self):
        b,o=self.setup_owner();item=o.observe(b.table())[(2,110)];b.members.remove(2)
        self.assertIsNone(o.sample(item));b.members.add(2)
        self.assertNotIn(item.key,o.observe(b.table()));self.assertFalse(o.terminate(item))

    def test_action_handle_false_membership_prevents_termination(self):
        class Race(JobBackend):
            def in_job(self,h,j):return False if h in self.actions else super().in_job(h,j)
        b=Race({1:(0,100,'root'),2:(1,110,'child')});o=Ownership(b,1,b.open(1),job_handle=99)
        self.assertFalse(o.terminate(o.observe(b.table())[(2,110)]));self.assertEqual(b.killed,[])

    def test_query_failure_cannot_later_wash_known_instances(self):
        b,o=self.setup_owner();item=o.observe(b.table())[(2,110)];b.job_valid=False
        self.assertEqual(o.observe(b.table()),{});b.job_valid=True
        self.assertNotIn(item.key,o.observe(b.table()));self.assertTrue(o.uncertain)

    def test_identity_loss_denies_even_when_membership_still_true(self):
        b,o=self.setup_owner();item=o.observe(b.table())[(2,110)];b.handles[item.handle][1]=999
        self.assertIsNone(o.sample(item));self.assertFalse(o.terminate(item));self.assertEqual(b.killed,[])

    def test_null_or_wrong_root_job_is_not_authority(self):
        b,_=self.setup_owner()
        for job in [0,100]:
            with self.assertRaises(RuntimeError):Ownership(b,1,b.open(1),job_handle=job)

    def test_wait_failed_is_sticky_unknown_not_normal_exit(self):
        b,o=self.setup_owner();item=o.observe(b.table())[(2,110)]
        b.alive_state=lambda h:None if h is item.handle else b.alive(h)
        self.assertNotIn(item.key,o.observe(b.table()));self.assertTrue(o.uncertain)
        b.alive_state=b.alive
        self.assertIsNone(o.sample(item));self.assertFalse(o.terminate(item));self.assertEqual(b.killed,[])

    def test_proved_orphan_action_rechecks_exact_action_handle(self):
        b,o=self.setup_owner();b.handles[o.root.handle][2]=False;b.rows.pop(1);b.candidates=[2]
        item=o.observe(b.table())[(2,110)]
        self.assertTrue(o.terminate(item));self.assertEqual(len(b.killed),1)
        self.assertIs(b.killed[0],b.actions[0]);self.assertFalse(o.uncertain)

    def test_first_job_proof_then_same_handle_normal_exit_is_not_admitted_or_unknown(self):
        class ExitAfterProof(JobBackend):
            def in_job(self,h,j):
                member=super().in_job(h,j)
                if self.handles[h][0]==2 and member is True:self.handles[h][2]=False
                return member
        b=ExitAfterProof({1:(0,100,'root'),2:(1,110,'short-child')})
        o=Ownership(b,1,b.open(1),job_handle=99)
        self.assertNotIn((2,110),o.observe(b.table()))
        self.assertFalse(o.uncertain,'a proved original HANDLE ending normally between admission checks is not an unknown candidate')
        self.assertEqual(b.actions,[]);self.assertEqual(o.excluded,{})

    def test_admitted_handle_exit_between_known_loop_and_proof_is_not_unknown(self):
        b,o=self.setup_owner();item=o.observe(b.table())[(2,110)];checks=0
        def alive(h):
            nonlocal checks
            if h is item.handle:
                checks+=1
                if checks==2:b.handles[h][2]=False
            return b.alive(h)
        b.alive_state=alive
        self.assertNotIn(item.key,o.observe(b.table()));self.assertFalse(o.uncertain)
        self.assertEqual(b.actions,[])

    def test_unproved_first_candidate_normal_exit_remains_sticky_unknown(self):
        class ExitBeforeProof(JobBackend):
            def open(self,pid):
                h=super().open(pid)
                if pid==2:self.handles[h][2]=False
                return h
        b=ExitBeforeProof({1:(0,100,'root'),2:(1,110,'unproved-child')});o=Ownership(b,1,b.open(1),job_handle=99)
        self.assertNotIn((2,110),o.observe(b.table()));self.assertTrue(o.uncertain)
        self.assertEqual(b.actions,[])

if __name__=='__main__':unittest.main()
