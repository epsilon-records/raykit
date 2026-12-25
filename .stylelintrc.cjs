/**
 * Stylelint configuration for the RayKit static site.
 *
 * `no-descending-specificity` is disabled on purpose: the hand-authored
 * stylesheet is intentionally ordered for readability and the flagged rules
 * set different properties, so reordering would churn approved design CSS
 * without changing the computed cascade. All other standard rules apply.
 */
module.exports = {
  extends: ['stylelint-config-standard'],
  ignoreFiles: ['dist/**', 'node_modules/**', 'docs/**'],
  rules: {
    'no-descending-specificity': null,
  },
};
