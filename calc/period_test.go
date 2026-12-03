package calc

import "testing"

func TestPeriodDaysInclusive(t *testing.T) {
	tests := []struct {
		name, start, end string
		want             int
		wantErr          bool
	}{
		{"single day", "2026-10-01", "2026-10-01", 1, false},
		{"inclusive range", "2026-10-01", "2026-10-17", 17, false},
		{"year boundary", "2026-12-31", "2027-01-01", 2, false},
		{"reversed", "2026-10-17", "2026-10-01", 0, true},
		{"invalid date", "2026-02-30", "2026-03-01", 0, true},
	}
	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			got, err := PeriodDays(tt.start, tt.end)
			if (err != nil) != tt.wantErr {
				t.Fatalf("PeriodDays() error = %v, wantErr %v", err, tt.wantErr)
			}
			if got != tt.want {
				t.Fatalf("PeriodDays() = %d, want %d", got, tt.want)
			}
		})
	}
}
