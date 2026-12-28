import unittest
from acceptance import CASES, blockers, object_only, template


class Acceptance(unittest.TestCase):
    def test_incomplete_records_never_pass(self):
        self.assertEqual(CASES, [f'T{i:02}' for i in range(1, 15)])
        identity = dict(size_bytes=3_000_000, sha256='sample')
        record = template(identity)
        self.assertTrue(blockers(record, identity))
        record.update(windows_build=22631, edition='Enterprise', authorization='test')
        run = dict(renderer='Hardware', first_paint_ms=300, idle_working_set_bytes=20_000_000,
                   idle_cpu_ms_over_3s=0)
        gui = dict(sha256='sample', windows_build=22631, default=run,
                   forced_warp=dict(run, renderer='WARP'))
        record['gui'] = gui
        for observers in record['exposure'].values():
            for check in observers.values():
                check.update(result='Pass', evidence='fixture')
        for row in record['tests'].values():
            row.update(result='Pass', reviewer='fixture', evidence='fixture')
        self.assertEqual(blockers(record, identity), [])
        permanent = record['exposure']['wifi_permanent']['ordinary']
        for result in ('NotRun', 'Blocked', 'Fail', 'NotApplicable'):
            permanent.update(result=result)
            self.assertTrue(blockers(record, identity))
        permanent.update(reason='No built-in Wi-Fi on fixture host')
        self.assertTrue(blockers(record, identity))
        for field in ('wifi_current', 'wifi_permanent'):
            for row in record['exposure'][field].values():
                row.update(result='NotApplicable', reason='No built-in Wi-Fi on fixture host')
        self.assertEqual(blockers(record, identity), [])
        kernel = record['exposure']['internal_storage'].pop('kernel')
        self.assertTrue(blockers(record, identity))
        record['exposure']['internal_storage']['kernel'] = kernel
        self.assertTrue(blockers(record, dict(identity, sha256='other')))
        for invalid in (None, dict(gui, sha256='other'), dict(gui, windows_build=22632),
                        dict(gui, forced_warp=run), dict(gui, default=gui['forced_warp']),
                        dict(gui, forced_warp=dict(gui['forced_warp'], idle_cpu_ms_over_3s=None))):
            self.assertTrue(blockers(dict(record, gui=invalid), identity))
        for key, value in [('idle_cpu_ms_over_3s', -1), ('idle_cpu_ms_over_3s', float('inf')),
                           ('first_paint_ms', 301), ('idle_working_set_bytes', 20_000_001),
                           ('first_paint_ms', True), ('first_paint_ms', float('nan'))]:
            bad = dict(record, gui=dict(gui, default=dict(run, **{key: value})))
            self.assertTrue(blockers(bad, identity))
        for result in ('NotRun', 'Fail', 'Blocked'):
            record['tests']['T04']['result'] = result
            self.assertTrue(blockers(record, identity))
        record['tests']['T04'].update(result='Pass', evidence=' ')
        self.assertTrue(blockers(record, identity))
        del record['tests']['T04']
        self.assertTrue(blockers(record, identity))
        with self.assertRaises(ValueError):
            object_only([('T04', 'Fail'), ('T04', 'Pass')])
