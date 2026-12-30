# Spec Delta

## MODIFIED Requirements

### Requirement: Shipped software and pending hardware are distinguished
Project documentation SHALL identify the contract, SDK, CLI and native NTAG evaluation code as available. It MUST distinguish these from qualified hardware, full card transport qualification, provisioning and the separate NFT Pokédex preparation and NFT Studio writing applications. Hardware availability, qualification and independent audit claims MUST require separate evidence.

#### Scenario: A future agent plans hardware integration
- **WHEN** it reads the project baseline
- **THEN** it can identify the missing hardware work and cannot treat a passing software test as completed real-card qualification
