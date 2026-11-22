# Makefile du CV (français + anglais)
#
#   make           -> compile les deux versions (PDF à la racine)
#   make fr        -> uniquement la version française
#   make en        -> uniquement la version anglaise
#   make clean     -> supprime les fichiers intermédiaires (dossier build/)
#   make distclean -> supprime aussi les PDF générés

MAIN   := resume
PREAMB := preamble.tex

# Noms des PDF générés (libres)
PDF_FR := cv_chachura.pdf
PDF_EN := resume_chachura.pdf

BUILD  := build
LATEX  := pdflatex -interaction=nonstopmode -halt-on-error -output-directory=$(BUILD)

.PHONY: all fr en clean distclean

all: fr en
fr: $(PDF_FR)
en: $(PDF_EN)

# Langue associée à chaque PDF (transmise à LaTeX via \CVLANG, voir preamble.tex)
$(PDF_FR): CVL := fr
$(PDF_EN): CVL := en

$(PDF_FR) $(PDF_EN): $(MAIN).tex $(PREAMB)
	@mkdir -p $(BUILD)
	@echo "==> Compilation ($(CVL)) -> $@"
	@$(LATEX) -jobname=$(basename $@) "\def\CVLANG{$(CVL)}\input{$(MAIN).tex}" > $(BUILD)/$(basename $@).stdout \
		|| { tail -40 $(BUILD)/$(basename $@).stdout; exit 1; }
	@cp $(BUILD)/$@ $@
	@pages=$$(grep -o '[0-9]* page' $(BUILD)/$(basename $@).log | tail -1 | cut -d' ' -f1); \
	if [ "$$pages" != "1" ]; then echo "ATTENTION : $@ fait $$pages pages (objectif : 1)"; else echo "OK : $@ (1 page)"; fi

clean:
	rm -rf $(BUILD)

distclean: clean
	rm -f $(PDF_FR) $(PDF_EN)