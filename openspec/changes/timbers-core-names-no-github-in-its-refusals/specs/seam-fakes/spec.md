# Spec Delta

## ADDED Requirements

### Requirement: The fakes give the words of a CI service that does not exist

The fakes' binding SHALL give the words of a CI service named `Builds`, which
no profile knows, so a test of the core tells the words that the core was
given from words of its own.

#### Scenario: The fakes bound

- **WHEN** a test binds the fakes and sets no words
- **THEN** each of the words given names `Builds`, and none names `GitHub`
