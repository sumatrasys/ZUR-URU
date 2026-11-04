# DungBeetle26 (DB26) Unified Academic Benchmark Suite Makefile
.PHONY: all compact standard extended verify benchmark clean

all: compact

compact:
	python3 fetch_dungbeetle.py --tier compact
	python3 verify_dungbeetle.py

standard:
	python3 fetch_dungbeetle.py --tier standard
	python3 verify_dungbeetle.py

extended:
	python3 fetch_dungbeetle.py --tier extended
	python3 verify_dungbeetle.py

verify:
	python3 verify_dungbeetle.py

benchmark:
	python3 benchmark_db26.py --tier compact --iterations 3

clean:
	rm -rf tiers downloads results scratch /dev/shm/db26_bench

