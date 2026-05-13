import Foundation
import Security

@objc public class SecureEnclaveManager: NSObject {
    private let tagPrefix = "SOVEREIGN_"

    /// Generates an EC P-256 keypair directly inside the Apple Secure Enclave.
    @objc public func generateKey(keyId: String) -> SecKey? {
        let tag = (tagPrefix + keyId).data(using: .utf8)!
        
        let attributes: [String: Any] = [
            kSecAttrKeyType as String: kSecAttrKeyTypeECSECPrimeRandom,
            kSecAttrKeySizeInBits as String: 256,
            kSecAttrTokenID as String: kSecAttrTokenIDSecureEnclave,
            kSecPrivateKeyAttrs as String: [
                kSecAttrIsPermanent as String: true,
                kSecAttrApplicationTag as String: tag,
                kSecAttrAccessControl as String: SecAccessControlCreateWithFlags(
                    kCFAllocatorDefault,
                    kSecAttrAccessibleWhenUnlockedThisDeviceOnly,
                    [.privateKeyUsage],
                    nil
                )!
            ]
        ]
        
        var error: Unmanaged<CFError>?
        guard let privateKey = SecKeyCreateRandomKey(attributes as CFDictionary, &error) else {
            let err = error!.takeRetainedValue() as Error
            print("SecureEnclave Error: Failed to generate key for \(keyId): \(err.localizedDescription)")
            return nil
        }
        
        // Only a reference/public key can be copied; the private bytes stay inside the enclave.
        return SecKeyCopyPublicKey(privateKey)
    }

    /// Deletes a specific key from the Secure Enclave using its identifier.
    @objc public func deleteKey(keyId: String) {
        let tag = (tagPrefix + keyId).data(using: .utf8)!
        
        let query: [String: Any] = [
            kSecClass as String: kSecClassKey,
            kSecAttrApplicationTag as String: tag,
            kSecAttrKeyType as String: kSecAttrKeyTypeECSECPrimeRandom
        ]
        
        let status = SecItemDelete(query as CFDictionary)
        if status != errSecSuccess && status != errSecItemNotFound {
            print("SecureEnclave Error: Failed to delete key \(keyId). OSStatus: \(status)")
        }
    }

    /// Wipes all SOVEREIGN keys during the panic protocol.
    @objc public func deleteAllKeys() -> Bool {
        let query: [String: Any] = [
            kSecClass as String: kSecClassKey,
            kSecAttrKeyType as String: kSecAttrKeyTypeECSECPrimeRandom,
            kSecMatchLimit as String: kSecMatchLimitAll,
            kSecReturnAttributes as String: true
        ]
        
        var result: AnyObject?
        let status = SecItemCopyMatching(query as CFDictionary, &result)
        
        if status == errSecItemNotFound {
            print("SecureEnclave: No SOVEREIGN keys found to delete.")
            return true
        } else if status == errSecAuthFailed {
            print("SecureEnclave Error: Authorization failed while fetching keys (errSecAuthFailed).")
            return false
        } else if status != errSecSuccess {
            print("SecureEnclave Error: Keychain query failed with status: \(status)")
            return false
        }
        
        var success = true
        if let items = result as? [[String: Any]] {
            for item in items {
                if let tagData = item[kSecAttrApplicationTag as String] as? Data,
                   let tagStr = String(data: tagData, encoding: .utf8),
                   tagStr.hasPrefix(tagPrefix) {
                    
                    let deleteQuery: [String: Any] = [
                        kSecClass as String: kSecClassKey,
                        kSecAttrApplicationTag as String: tagData
                    ]
                    
                    let delStatus = SecItemDelete(deleteQuery as CFDictionary)
                    if delStatus != errSecSuccess && delStatus != errSecItemNotFound {
                        print("SecureEnclave Error: Failed to delete an item. OSStatus: \(delStatus)")
                        success = false
                    }
                }
            }
        }
        return success
    }
}
