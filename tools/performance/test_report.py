import unittest

from report import metrics


class PresentationTest(unittest.TestCase):
    def test_old_render_in_flight_does_not_count_as_new_feedback(self):
        row = {
            'marks': dict(cold=0, shop=1, check=2, restore=3, scroll=4, end=5, input=6),
            'frames': [(0.1,0.2,100), (1.01,1.02,100), (1.03,1.08,100),
                       (2.03,2.08,100), (3.03,3.08,100), (6.03,6.08,100)],
            'receipts': [(at + .025, f'ACK {action} true')
                         for at,action in [(1,'shop'),(2,'check'),(3,'restore'),(6,'input')]]
                         + [(4,'ACK up true')]*60,
            'acquisitions': [(1.01,'cold'), (1.03,'shop'), (2.03,'check'),
                             (3.03,'restore'), (6.03,'input')],
        }
        self.assertAlmostEqual(metrics(row)['shop'], 80)
        row['acquisitions'].remove((1.03,'shop'))
        with self.assertRaises(ValueError):
            metrics(row)
