# Public references

> **NOT MEDICAL ADVICE. NOT A DIAGNOSTIC DEVICE. For educational and illustrative use only, with synthetic data. Do not use for any clinical decision. Consult a licensed clinician. This software is not FDA-cleared or FDA-approved and is not a medical device.**

The reference ranges and rules in this demo were written for teaching, using general public sources for
orientation. No text from these sources is reproduced; thresholds and ideas are paraphrased, and some values
are rounded. Real reference ranges depend on the laboratory, the assay, and the person. Check the source
documents themselves if you need authoritative values.

* **WHO-HB-2011**: WHO. Haemoglobin concentrations for the diagnosis of anaemia and assessment of severity. WHO/NMH/NHD/MNM/11.1 (2011). https://www.who.int/publications/i/item/WHO-NMH-NHD-MNM-11.1
* **AGA-IDA-2020**: Ko CW, et al. AGA Clinical Practice Guidelines on the Gastrointestinal Evaluation of Iron Deficiency Anemia. Gastroenterology 2020;159:1085-1094.
* **ADA-SOC**: American Diabetes Association. Standards of Care in Diabetes, section on Diagnosis and Classification of Diabetes (current edition). Diabetes Care. https://diabetesjournals.org/care
* **KDIGO-CKD-2012**: KDIGO 2012 Clinical Practice Guideline for the Evaluation and Management of Chronic Kidney Disease. Kidney Int Suppl 2013;3:1-150.
* **CKDEPI-2021**: Inker LA, et al. New Creatinine- and Cystatin C-Based Equations to Estimate GFR without Race. N Engl J Med 2021;385:1737-1749. doi:10.1056/NEJMoa2102953
* **ATA-HYPO-2014**: Jonklaas J, et al. Guidelines for the Treatment of Hypothyroidism (American Thyroid Association). Thyroid 2014;24:1670-1751. (Used only for how the TSH / free T4 pattern is described.)
* **ATA-HYPER-2016**: Ross DS, et al. 2016 American Thyroid Association Guidelines for Diagnosis and Management of Hyperthyroidism. Thyroid 2016;26:1343-1421. (Used only for how the TSH / free T4 pattern is described.)
* **ACG-LIVER-2017**: Kwo PY, Cohen SM, Lim JK. ACG Clinical Guideline: Evaluation of Abnormal Liver Chemistries. Am J Gastroenterol 2017;112:18-35.
* **MEDLINEPLUS**: MedlinePlus (U.S. National Library of Medicine) Lab Tests pages: general descriptions and typical adult reference ranges. https://medlineplus.gov/lab-tests/

## How each source is used

* **Reference ranges** (`blood_panel_dx/analytes.py`): typical adult figures of the kind shown in the MedlinePlus lab-test pages, rounded; sex-specific where common (hemoglobin, hematocrit, red cells, ferritin, iron, creatinine, GGT, ESR).
* **Anemia rules**: hemoglobin below the sex-specific range (the WHO publication gives the commonly cited thresholds), then red-cell size (MCV) and iron markers to separate the three patterns; the AGA guideline is the reference for iron-deficiency markers.
* **Thyroid rules**: the TSH / free T4 combinations commonly used to describe overt and subclinical patterns (ATA documents).
* **Glucose rules**: A1c 5.7-6.4% and fasting glucose 100-125 mg/dL for the prediabetes range; A1c 6.5% or higher and fasting glucose 126 mg/dL or higher for the diabetes range (ADA Standards of Care). Real standards require confirmation by repeat testing.
* **Kidney rule**: eGFR below 60 mL/min/1.73 m2 (the KDIGO threshold) using the CKD-EPI 2021 creatinine equation (Inker et al.).
* **Liver rules**: the hepatocellular / cholestatic / mixed description of enzyme patterns (ACG guideline).
* **Infection / inflammation rules**: general descriptions of white-cell differentials, CRP and ESR (MedlinePlus).

Please verify details against the original publications.
