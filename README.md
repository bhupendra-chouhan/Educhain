# CryptoWill Keeper

## Project Title

**CryptoWill Keeper** - Blockchain-Based Inheritance Distribution System

## Project Description

CryptoWill Keeper is a decentralized smart contract solution built on the Stellar blockchain using Soroban SDK. It provides a secure, automated inheritance distribution system that triggers asset transfer to beneficiaries based on verifiable inactivity conditions. The contract eliminates the need for traditional legal intermediaries while ensuring that digital assets are transferred to designated beneficiaries when the creator becomes inactive for a specified period.

The system works on a simple "dead man's switch" principle: the will creator must periodically check-in to prove they are active. If the creator fails to check-in within the defined inactivity period, beneficiaries can execute the will and claim the inheritance.

## Project Vision

Our vision is to revolutionize inheritance planning in the digital age by:

- **Democratizing Estate Planning**: Making inheritance distribution accessible to everyone, regardless of geographical location or financial status
- **Eliminating Intermediaries**: Removing the need for expensive lawyers and executors through smart contract automation
- **Ensuring Transparency**: Providing a transparent, immutable record of inheritance intentions on the blockchain
- **Protecting Digital Assets**: Ensuring that cryptocurrencies and digital assets are not lost due to unforeseen circumstances
- **Building Trust**: Creating a trustless system where neither party needs to rely on third-party execution

We envision a future where digital inheritance is as simple as creating a smart contract, empowering individuals to have complete control over their digital legacy.

## Key Features

### 1. **Simple Will Creation**

- Create an inheritance will with just one function call
- Specify beneficiary address and inheritance amount
- Set custom inactivity period based on personal preferences
- Single will per contract for simplified management

### 2. **Check-In Mechanism**

- Periodic check-in system to prove creator's activity
- Resets the inactivity timer with each check-in
- Only the creator can perform check-ins
- Prevents premature will execution

### 3. **Automated Execution**

- Beneficiary can claim inheritance after inactivity period expires
- Automatic verification of time conditions
- One-time execution to prevent double-claiming
- Immutable execution record on blockchain

### 4. **Transparency and Security**

- View will details at any time
- Blockchain-based verification of all actions
- Authorization checks for all critical functions
- Protected against unauthorized access

### 5. **Time-Based Triggers**

- Leverages Stellar ledger timestamps
- Precise tracking of inactivity periods
- No manual intervention required
- Mathematically verifiable conditions

## Contract Details
- Contract Address: CDKHR52J2NL5ZAPBRYTH3IJ4S3UWYSJY6R5X3Q5U26TE4HAFCZAKIZXI
![alt text](image.png)

## Future Scope

### Short-Term Enhancements

1. **Multiple Beneficiaries**: Support for distributing assets among multiple beneficiaries with percentage allocations
2. **Asset Diversity**: Extend support beyond native tokens to include custom tokens and NFTs
3. **Will Updates**: Allow creators to modify beneficiaries, amounts, and inactivity periods
4. **Emergency Contacts**: Add trusted contacts who can trigger notifications before will execution

### Medium-Term Development

5. **Conditional Triggers**: Implement additional trigger conditions beyond time-based inactivity:
   - Oracle-based verification of life events
   - Multi-signature requirements
   - Health data integration (with privacy protections)
6. **Notification System**: Off-chain notification service to alert creators before inactivity period expires
7. **Tiered Distribution**: Gradual asset release over time periods
8. **Dispute Resolution**: Implement a challenge period where wills can be contested

### Long-Term Vision

9. **Cross-Chain Compatibility**: Extend functionality to multiple blockchain networks
10. **Legal Integration**: Partner with legal systems to make smart contract wills legally binding
11. **AI-Powered Advisors**: Integrate AI to help users optimize their inheritance planning
12. **Privacy Layers**: Implement zero-knowledge proofs to keep will details private until execution
13. **DAO Governance**: Community-driven protocol improvements and dispute resolution
14. **Insurance Integration**: Partner with decentralized insurance protocols for additional beneficiary protections

### Enterprise Features

15. **Corporate Succession**: Adapt the system for business ownership transfer
16. **Trust Fund Management**: Create time-locked trusts with conditional releases
17. **Charitable Donations**: Automatic donation triggers to verified charitable organizations
18. **Multi-Language Support**: Expand accessibility with internationalization

---

## Technical Requirements

- Soroban SDK
- Rust programming language
- Stellar blockchain network

## Getting Started

Deploy the smart contract to Stellar's Soroban network and interact with it using the four main functions:

- `create_will()` - Initialize your inheritance plan
- `check_in()` - Prove your activity and reset timer
- `execute_will()` - Claim inheritance (beneficiary only)
- `view_will()` - View current will details

---

**CryptoWill Keeper** - Securing Your Digital Legacy on the Blockchain
