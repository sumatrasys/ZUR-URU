.PHONY: all compact standard extended verify benchmark benchmark-standard benchmark-categories package clean

PYTHON ?= python3

all: compact verify

compact:
	$(PYTHON) fetch_dungbeetle.py --tier compact

standard:
	$(PYTHON) fetch_dungbeetle.py --tier standard

extended:
	$(PYTHON) fetch_dungbeetle.py --tier extended

verify:
	$(PYTHON) verify_dungbeetle.py

benchmark:
	$(PYTHON) benchmark_db26.py --tier compact --iterations 3

benchmark-standard:
	$(PYTHON) benchmark_db26.py --tier standard --iterations 3

benchmark-categories:
	$(PYTHON) benchmark_db26.py --tier compact --by-category --iterations 2

package:
	$(PYTHON) package_dungbeetle.py --tier compact

package-standard:
	$(PYTHON) package_dungbeetle.py --tier standard

clean:
	rm -rf /dev/shm/db26_bench
	rm -rf packages/*.tmp
