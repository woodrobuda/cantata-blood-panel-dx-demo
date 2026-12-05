# Candidate-pattern rules

> **NOT MEDICAL ADVICE. NOT A DIAGNOSTIC DEVICE. For educational and illustrative use only, with synthetic data. Do not use for any clinical decision. Consult a licensed clinician. This software is not FDA-cleared or FDA-approved and is not a medical device.**

Generated from `blood_panel_dx/rules.py` by `python scripts/gen_rules_doc.py`. Do not edit by hand.

A rule fires when **all** *Required* criteria hold and, if present, **at least one** *Any of* criterion holds. *Supporting* criteria never block a rule; they are shown as extra evidence. Every result is worded "Pattern consistent with ..." and is a prompt for a conversation with a licensed clinician, never a diagnosis.

## R-ANEM-IDA: iron-deficiency anemia

*Family:* Anemia

*Required:* Hemoglobin below range; Mean corpuscular volume below range

*Any of:* Ferritin below range **or** Transferrin saturation (iron / TIBC) below range

*Supporting:* Red cell distribution width above range; Serum iron below range; Total iron-binding capacity above range

*Limitations:* Other causes of small red cells (for example thalassemia traits) can look similar; ferritin also rises with inflammation.

*Sources:* WHO-HB-2011, AGA-IDA-2020, MEDLINEPLUS

## R-ANEM-MACRO: macrocytic anemia (large red cells)

*Family:* Anemia

*Required:* Hemoglobin below range; Mean corpuscular volume above range

*Any of:* (none)

*Supporting:* Vitamin B12 below range; Folate below range; Red cell distribution width above range

*Limitations:* Large red cells have many possible causes, including medications, alcohol, liver and thyroid conditions.

*Sources:* WHO-HB-2011, MEDLINEPLUS

## R-ANEM-ACD: anemia of chronic disease or inflammation

*Family:* Anemia

*Required:* Hemoglobin below range; Mean corpuscular volume not above range; Ferritin not below range

*Any of:* C-reactive protein above range **or** Erythrocyte sedimentation rate above range

*Supporting:* Serum iron below range; Transferrin saturation (iron / TIBC) below range; Total iron-binding capacity below range

*Limitations:* Iron deficiency can coexist with inflammation and is hard to separate using these tests alone.

*Sources:* WHO-HB-2011, MEDLINEPLUS

## R-ANEM-NORMO: normocytic anemia (nonspecific)

*Family:* Anemia

*Required:* Hemoglobin below range; Mean corpuscular volume within range

*Any of:* (none)

*Supporting:* (none)

*Hidden when these also fire:* R-ANEM-ACD

*Limitations:* A nonspecific pattern with many possible causes.

*Sources:* WHO-HB-2011, MEDLINEPLUS

## R-THY-HYPO: underactive thyroid (hypothyroid pattern: high TSH with low free T4)

*Family:* Thyroid

*Required:* Thyroid-stimulating hormone above range; Free thyroxine (free T4) below range

*Any of:* (none)

*Supporting:* (none)

*Limitations:* Acute illness and some medications can shift thyroid tests temporarily.

*Sources:* ATA-HYPO-2014, MEDLINEPLUS

## R-THY-SUBHYPO: mildly underactive thyroid (subclinical hypothyroid pattern: high TSH, free T4 within range)

*Family:* Thyroid

*Required:* Thyroid-stimulating hormone above range; Free thyroxine (free T4) within range

*Any of:* (none)

*Supporting:* (none)

*Limitations:* Often needs repeat testing before it means anything.

*Sources:* ATA-HYPO-2014, MEDLINEPLUS

## R-THY-HYPER: overactive thyroid (hyperthyroid pattern: low TSH with high free T4)

*Family:* Thyroid

*Required:* Thyroid-stimulating hormone below range; Free thyroxine (free T4) above range

*Any of:* (none)

*Supporting:* (none)

*Limitations:* Acute illness and some medications can shift thyroid tests temporarily.

*Sources:* ATA-HYPER-2016, MEDLINEPLUS

## R-THY-SUBHYPER: mildly overactive thyroid (subclinical hyperthyroid pattern: low TSH, free T4 within range)

*Family:* Thyroid

*Required:* Thyroid-stimulating hormone below range; Free thyroxine (free T4) within range

*Any of:* (none)

*Supporting:* (none)

*Limitations:* Often needs repeat testing before it means anything.

*Sources:* ATA-HYPER-2016, MEDLINEPLUS

## R-GLU-DM: diabetes (A1c or fasting glucose in the diabetes range)

*Family:* Glucose

*Required:* (none)

*Any of:* Hemoglobin A1c >= 6.5 % **or** Glucose (fasting) >= 126 mg/dL

*Supporting:* (none)

*Limitations:* Standards call for confirmation with a repeat test; one panel cannot establish this, and fasting status is assumed.

*Sources:* ADA-SOC

## R-GLU-PRE: prediabetes (A1c or fasting glucose in the prediabetes range)

*Family:* Glucose

*Required:* (none)

*Any of:* Hemoglobin A1c >= 5.7 % **or** Glucose (fasting) >= 100 mg/dL

*Supporting:* (none)

*Hidden when these also fire:* R-GLU-DM

*Limitations:* Fasting status is assumed; repeat testing is usual.

*Sources:* ADA-SOC

## R-KID-LOWGFR: reduced kidney filtration (low estimated GFR)

*Family:* Kidney

*Required:* Estimated GFR (CKD-EPI 2021) < 60 mL/min/1.73m2

*Any of:* (none)

*Supporting:* Creatinine above range; Blood urea nitrogen above range

*Limitations:* Chronic kidney disease requires reduced function persisting 3 months or more plus other markers; this tool sees one time point. Muscle mass, diet and hydration affect creatinine.

*Sources:* KDIGO-CKD-2012, CKDEPI-2021

## R-LIV-HEPATO: a hepatocellular liver-enzyme pattern (ALT/AST elevated, ALP not elevated)

*Family:* Liver

*Required:* Alkaline phosphatase not above range

*Any of:* Alanine aminotransferase above range **or** Aspartate aminotransferase above range

*Supporting:* Alanine aminotransferase above range; Aspartate aminotransferase above range; Total bilirubin above range

*Limitations:* Enzyme elevations are nonspecific; muscle injury, medications, alcohol and many other factors can contribute.

*Sources:* ACG-LIVER-2017, MEDLINEPLUS

## R-LIV-CHOLEST: a cholestatic liver-enzyme pattern (ALP and GGT elevated)

*Family:* Liver

*Required:* Alkaline phosphatase above range; Gamma-glutamyl transferase above range

*Any of:* (none)

*Supporting:* Total bilirubin above range

*Limitations:* ALP also rises with bone conditions and pregnancy; GGT helps separate liver from bone sources.

*Sources:* ACG-LIVER-2017, MEDLINEPLUS

## R-LIV-MIXED: a mixed liver-enzyme pattern (ALT/AST and ALP elevated)

*Family:* Liver

*Required:* Alkaline phosphatase above range

*Any of:* Alanine aminotransferase above range **or** Aspartate aminotransferase above range

*Supporting:* Gamma-glutamyl transferase above range; Total bilirubin above range

*Limitations:* Enzyme elevations are nonspecific and have many possible causes.

*Sources:* ACG-LIVER-2017, MEDLINEPLUS

## R-INF-NEUTRO: a neutrophil-predominant white-cell pattern (seen with bacterial infection and other acute inflammation)

*Family:* Infection / inflammation

*Required:* White blood cells above range; Neutrophils (absolute) above range

*Any of:* (none)

*Supporting:* C-reactive protein above range; Erythrocyte sedimentation rate above range

*Limitations:* Steroids, stress and smoking also raise neutrophils.

*Sources:* MEDLINEPLUS

## R-INF-LYMPHO: a lymphocyte-predominant white-cell pattern (seen with some viral infections among other causes)

*Family:* Infection / inflammation

*Required:* Lymphocytes (absolute) above range; Neutrophils (absolute) not above range

*Any of:* (none)

*Supporting:* White blood cells above range; C-reactive protein above range

*Limitations:* Many causes, including recovery from other illnesses.

*Sources:* MEDLINEPLUS

## R-INF-INFLAM: nonspecific inflammation (raised CRP and/or ESR)

*Family:* Infection / inflammation

*Required:* (none)

*Any of:* C-reactive protein above range **or** Erythrocyte sedimentation rate above range

*Supporting:* (none)

*Hidden when these also fire:* R-INF-NEUTRO

*Limitations:* Raised markers say that something is going on, not what; age, obesity and many conditions affect them.

*Sources:* MEDLINEPLUS

## Sources

* **WHO-HB-2011**: WHO. Haemoglobin concentrations for the diagnosis of anaemia and assessment of severity. WHO/NMH/NHD/MNM/11.1 (2011). https://www.who.int/publications/i/item/WHO-NMH-NHD-MNM-11.1
* **AGA-IDA-2020**: Ko CW, et al. AGA Clinical Practice Guidelines on the Gastrointestinal Evaluation of Iron Deficiency Anemia. Gastroenterology 2020;159:1085-1094.
* **ADA-SOC**: American Diabetes Association. Standards of Care in Diabetes, section on Diagnosis and Classification of Diabetes (current edition). Diabetes Care. https://diabetesjournals.org/care
* **KDIGO-CKD-2012**: KDIGO 2012 Clinical Practice Guideline for the Evaluation and Management of Chronic Kidney Disease. Kidney Int Suppl 2013;3:1-150.
* **CKDEPI-2021**: Inker LA, et al. New Creatinine- and Cystatin C-Based Equations to Estimate GFR without Race. N Engl J Med 2021;385:1737-1749. doi:10.1056/NEJMoa2102953
* **ATA-HYPO-2014**: Jonklaas J, et al. Guidelines for the Treatment of Hypothyroidism (American Thyroid Association). Thyroid 2014;24:1670-1751. (Used only for how the TSH / free T4 pattern is described.)
* **ATA-HYPER-2016**: Ross DS, et al. 2016 American Thyroid Association Guidelines for Diagnosis and Management of Hyperthyroidism. Thyroid 2016;26:1343-1421. (Used only for how the TSH / free T4 pattern is described.)
* **ACG-LIVER-2017**: Kwo PY, Cohen SM, Lim JK. ACG Clinical Guideline: Evaluation of Abnormal Liver Chemistries. Am J Gastroenterol 2017;112:18-35.
* **MEDLINEPLUS**: MedlinePlus (U.S. National Library of Medicine) Lab Tests pages: general descriptions and typical adult reference ranges. https://medlineplus.gov/lab-tests/
